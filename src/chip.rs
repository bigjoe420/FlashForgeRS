use anyhow::{Context, Result};
use espflash::connection::{Connection, ResetAfterOperation, ResetBeforeOperation};
use espflash::flasher::Flasher;
use serialport::{FlowControl, UsbPortInfo};

use crate::detect;

/// Open the serial port and bring the chip into bootloader sync through
/// espflash's connection sequence.
pub fn connect(port: &detect::FoundPort) -> Result<Flasher> {
    let port_name = port.name.clone();
    let serial_port = serialport::new(&port_name, 115_200)
        .flow_control(FlowControl::None)
        .open_native()
        .with_context(|| format!("failed to open serial port {port_name}"))?;

    let usb_info = port.usb.clone().unwrap_or(UsbPortInfo {
        vid: 0,
        pid: 0,
        serial_number: None,
        manufacturer: None,
        product: None,
    });

    let connection = Connection::new(
        serial_port,
        usb_info,
        ResetAfterOperation::HardReset,
        ResetBeforeOperation::DefaultReset,
        115_200,
    );

    Flasher::connect(connection, true, false, true, None, Some(921_600)).map_err(|err| {
        let hint = if port.is_esp {
            "the chip did not answer in download mode. Hold BOOT, press and release \
             RESET, release BOOT, then retry; if another program (serial monitor, \
             Arduino IDE) has the port open, close it first"
        } else {
            "this port does not look like a native Espressif USB device; make sure \
             the board is plugged in directly, not through a hub that drops the \
             reset lines"
        };
        anyhow::anyhow!("failed to sync with the bootloader on {port_name}: {err}. Fix: {hint}.")
    })
}

/// Identify the chip on the given port: family, revision, flash size,
/// crystal frequency, and MAC address, straight from the ROM/stub.
pub fn identify(port: &detect::FoundPort) -> Result<()> {
    let mut flasher = connect(port)?;
    let info = flasher
        .device_info()
        .context("connected, but failed to read chip identity")?;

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
