use anyhow::{Context, Result};
use serialport::{SerialPortType, UsbPortInfo};

const ESPRESSIF_VID: u16 = 0x303A;

struct Bridge {
    vid: u16,
    name: &'static str,
}

const BRIDGES: &[Bridge] = &[
    Bridge { vid: 0x10C4, name: "Silicon Labs CP210x" },
    Bridge { vid: 0x1A86, name: "WCH CH340/CH341" },
    Bridge { vid: 0x0403, name: "FTDI" },
];

#[derive(Clone)]
pub struct FoundPort {
    pub name: String,
    pub detail: String,
    pub is_esp: bool,
    /// True when the port is a known USB-UART bridge (CP210x, CH340, FTDI)
    /// rather than an Espressif-native USB device.
    pub is_bridge: bool,
    pub usb: Option<UsbPortInfo>,
}

pub fn scan() -> Result<Vec<FoundPort>> {
    let ports = serialport::available_ports().context("failed to enumerate serial ports")?;
    let mut found = Vec::new();
    for port in ports {
        let usb = match &port.port_type {
            SerialPortType::UsbPort(info) => Some(info.clone()),
            _ => None,
        };
        let (detail, is_esp, is_bridge) = match port.port_type {
            SerialPortType::UsbPort(UsbPortInfo { vid, pid, product, .. }) => {
                if vid == ESPRESSIF_VID {
                    (
                        format!(
                            "Espressif USB device (VID 0x{vid:04X}, PID 0x{pid:04X}){}",
                            product.as_deref().map(|p| format!(", product: {p}")).unwrap_or_default()
                        ),
                        true,
                        false,
                    )
                } else if let Some(bridge) = BRIDGES.iter().find(|b| b.vid == vid) {
                    (
                        format!(
                            "{} USB UART (VID 0x{vid:04X}, PID 0x{pid:04X}){}",
                            bridge.name,
                            product.as_deref().map(|p| format!(", product: {p}")).unwrap_or_default()
                        ),
                        false,
                        true,
                    )
                } else {
                    (
                        format!("USB serial device (VID 0x{vid:04X}, PID 0x{pid:04X})"),
                        false,
                        false,
                    )
                }
            }
            _ => ("native or virtual serial port".to_string(), false, false),
        };
        found.push(FoundPort { name: port.port_name, detail, is_esp, is_bridge, usb });
    }
    Ok(found)
}

/// The first port that looks like an Espressif device. When no
/// Espressif-native USB device is present, falls back to the only serial
/// port if there is exactly one (most dev boards use a CP210x/CH340/FTDI
/// bridge), or an error that tells the caller what to check instead.
pub fn first_esp_port() -> Result<FoundPort> {
    let found = scan()?;
    if let Some(port) = found.iter().find(|p| p.is_esp) {
        return Ok(port.clone());
    }
    if found.is_empty() {
        anyhow::bail!(
            "no serial ports found. If a board is plugged in, suspect the USB \
             cable first (charge-only cables show nothing), then run `flashforge doctor`"
        );
    }
    if found.len() == 1 {
        let port = found[0].clone();
        println!(
            "note: no Espressif-native USB device (VID 0x303A); using the only \
             serial port, {} ({}) — assuming an ESP32 behind this bridge",
            port.name, port.detail
        );
        return Ok(port);
    }
    anyhow::bail!(
        "no Espressif-native USB device (VID 0x303A) found, and several serial \
         ports are connected: {}. Boards behind a CP210x/CH340/FTDI bridge are \
         usually ESP32s; unplug every board except the one you want to flash, \
         or check the cable, driver, and power",
        found.iter().map(|p| format!("{} ({})", p.name, p.detail)).collect::<Vec<_>>().join("; ")
    );
}

pub fn info() -> Result<()> {
    let found = scan()?;
    if found.is_empty() {
        anyhow::bail!(
            "no serial ports found. If an ESP32 board is plugged in: check the USB cable \
             (charge-only cables are the most common cause), then run `flashforge doctor` \
             for driver and permission checks"
        );
    }
    println!("Serial ports:");
    for port in &found {
        let tag = if port.is_esp { "ESP32" } else { "     " };
        println!("  [{tag}] {} - {}", port.name, port.detail);
    }
    let esp_count = found.iter().filter(|p| p.is_esp).count();
    if esp_count == 0 {
        println!();
        println!("No Espressif-native USB device found. A board behind a CP210x or CH340");
        println!("bridge is still a valid ESP32; run `flashforge doctor` for driver and");
        println!("permission checks.");
    }
    Ok(())
}
