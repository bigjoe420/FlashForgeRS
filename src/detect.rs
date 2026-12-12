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

pub struct FoundPort {
    pub name: String,
    pub detail: String,
    pub is_esp: bool,
}

pub fn scan() -> Result<Vec<FoundPort>> {
    let ports = serialport::available_ports().context("failed to enumerate serial ports")?;
    let mut found = Vec::new();
    for port in ports {
        let (detail, is_esp) = match port.port_type {
            SerialPortType::UsbPort(UsbPortInfo { vid, pid, product, .. }) => {
                if vid == ESPRESSIF_VID {
                    (
                        format!(
                            "Espressif USB device (VID 0x{vid:04X}, PID 0x{pid:04X}){}",
                            product.as_deref().map(|p| format!(", product: {p}")).unwrap_or_default()
                        ),
                        true,
                    )
                } else if let Some(bridge) = BRIDGES.iter().find(|b| b.vid == vid) {
                    (
                        format!(
                            "{} USB UART (VID 0x{vid:04X}, PID 0x{pid:04X}){}",
                            bridge.name,
                            product.as_deref().map(|p| format!(", product: {p}")).unwrap_or_default()
                        ),
                        false,
                    )
                } else {
                    (
                        format!("USB serial device (VID 0x{vid:04X}, PID 0x{pid:04X})"),
                        false,
                    )
                }
            }
            _ => ("native or virtual serial port".to_string(), false),
        };
        found.push(FoundPort { name: port.port_name, detail, is_esp });
    }
    Ok(found)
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
        println!("bridge is still a valid ESP32; chip identification (family, MAC, flash");
        println!("size) lands with the espflash backend in Phase 2.");
    } else {
        println!();
        println!("Chip identification (family, MAC, flash size) lands with the");
        println!("espflash backend in Phase 2.");
    }
    Ok(())
}
