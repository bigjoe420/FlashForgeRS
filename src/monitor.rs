use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use serialport::SerialPort;

use crate::{chip, detect};

pub fn run() -> Result<()> {
    let port = detect::first_esp_port()?;
    println!("monitoring {} ({} baud). Press Ctrl+C to exit.", port.name, 115_200);

    let mut serial: Box<dyn SerialPort> = serialport::new(&port.name, 115_200)
        .timeout(Duration::from_millis(200))
        .open()
        .with_context(|| format!("failed to open serial port {}", port.name))?;

    // Ctrl+C must release the modem lines before exit. Killing the process
    // outright leaves DTR/RTS asserted on the Espressif USB-Serial-JTAG
    // driver and the board stays held in reset until a replug (verified on
    // ESP32-C5, 2026-12-12). The read timeout bounds how long a Ctrl+C
    // takes to land at 200 ms.
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = stop.clone();
    ctrlc::set_handler(move || stop_flag.store(true, Ordering::SeqCst))
        .context("failed to install Ctrl+C handler")?;

    let mut stdout = io::stdout();
    let mut buf = [0u8; 512];
    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        match serial.read(&mut buf) {
            Ok(0) => {}
            Ok(n) => {
                stdout.write_all(&buf[..n])?;
                stdout.flush()?;
            }
            Err(e) if e.kind() == io::ErrorKind::TimedOut => {}
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e).context("serial read failed; the board may have been unplugged"),
        }
    }

    drop(serial);
    chip::release_lines(&port.name);
    println!("\nmonitor: port closed cleanly; the board keeps running its firmware.");
    Ok(())
}
