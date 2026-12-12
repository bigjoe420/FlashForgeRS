use anyhow::{Context, Result};
use espflash::connection::{Connection, ResetAfterOperation, ResetBeforeOperation};
use espflash::flasher::Flasher;
use serialport::{FlowControl, SerialPort, UsbPortInfo};

use crate::detect;

/// Open the serial port and bring the chip into bootloader sync through
/// espflash's connection sequence.
pub fn connect(port: &detect::FoundPort) -> Result<Flasher> {
    let port_name = port.name.clone();
    let usb_info = port.usb.clone().unwrap_or(UsbPortInfo {
        vid: 0,
        pid: 0,
        serial_number: None,
        manufacturer: None,
        product: None,
    });

    // A chip that was just hard-reset (for example by a previous flash
    // in the same session) can miss the first sync attempt while the ROM
    // boots. Give it a moment, then retry a few times.
    let mut last_err = None;
    for attempt in 1..=3 {
        // Release the reset and boot lines, then pulse RTS (reset, active
        // low): assert 150 ms, release. A chip stuck after a previous
        // session only recovers on a real reset edge, not on a level
        // deassert alone (verified on ESP32-C5 native USB, 2026-12-12).
        match try_connect(&port_name, &usb_info, true)
            .or_else(|e| {
                last_err = Some(e);
                try_connect(&port_name, &usb_info, false)
            }) {
            Ok(flasher) => return Ok(flasher),
            Err(err) => {
                last_err = Some(err);
                eprintln!("connect attempt {attempt}/3 failed, retrying after settle delay...");
                std::thread::sleep(std::time::Duration::from_millis(1500));
            }
        }
    }

    let err = last_err.expect("at least one connect attempt ran");
    let hint = if port.is_esp {
        "the chip did not answer in download mode. Hold BOOT, press and release \
         RESET, release BOOT, then retry; if another program (serial monitor, \
         Arduino IDE) has the port open, close it first"
    } else {
        "this port does not look like a native Espressif USB device; make sure \
         the board is plugged in directly, not through a hub that drops the \
         reset lines"
    };
    Err(anyhow::anyhow!(
        "failed to sync with the bootloader on {port_name}: {err}. Fix: {hint}."
    ))
}

fn try_connect(
    port_name: &str,
    usb_info: &UsbPortInfo,
    use_stub: bool,
) -> Result<Flasher> {
    let mut serial_port = serialport::new(port_name, 115_200)
        .flow_control(FlowControl::None)
        .open_native()
        .with_context(|| format!("failed to open serial port {port_name}"))?;

    let _ = serial_port.write_data_terminal_ready(false);
    let _ = serial_port.write_request_to_send(false);
    std::thread::sleep(std::time::Duration::from_millis(300));
    let _ = serial_port.write_request_to_send(true);
    std::thread::sleep(std::time::Duration::from_millis(150));
    let _ = serial_port.write_request_to_send(false);
    std::thread::sleep(std::time::Duration::from_millis(300));

    let connection = Connection::new(
        serial_port,
        usb_info.clone(),
        ResetAfterOperation::HardReset,
        ResetBeforeOperation::DefaultReset,
        115_200,
    );

    Flasher::connect(connection, use_stub, false, true, None, Some(921_600))
        .map_err(|err| anyhow::anyhow!(err.to_string()))
}

/// Deassert DTR/RTS and briefly open the port, so the chip is not left
/// held in reset when the port handle is dropped. Windows leaves the
/// modem control lines in their last state on close for the Espressif
/// USB-Serial-JTAG driver; without this, the board goes silent after a
/// flash until it is power-cycled or explicitly pulsed (verified on
/// ESP32-C5 native USB, 2026-12-12).
pub fn release_lines(port_name: &str) {
    if let Ok(mut serial) = serialport::new(port_name, 115_200)
        .flow_control(FlowControl::None)
        .open_native()
    {
        let _ = serial.write_data_terminal_ready(false);
        let _ = serial.write_request_to_send(false);
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Identify the chip on the given port: family, revision, flash size,
/// crystal frequency, and MAC address, straight from the ROM/stub.
pub fn identify(port: &detect::FoundPort) -> Result<()> {
    let mut flasher = connect(port)?;
    let result = flasher
        .device_info()
        .context("connected, but failed to read chip identity")?;
    drop(flasher);
    release_lines(&port.name);

    let info = result;

    println!("Port:       {}", port.name);
    println!("Chip:       {:?}", info.chip);
    match info.revision {
        Some((major, minor)) => println!("Revision:   v{major}.{minor}"),
        None => println!("Revision:   unknown"),
    }
    println!("Flash size: {}", info.flash_size);
    println!("Crystal:    {:?}", info.crystal_frequency);
    if let Some(mac) = info.mac_address {
        println!("MAC:        {mac}");
    } else {
        println!("MAC:        not available (secure download mode)");
    }
    if !info.features.is_empty() {
        println!("Features:   {}", info.features.join(", "));
    }
    Ok(())
}
