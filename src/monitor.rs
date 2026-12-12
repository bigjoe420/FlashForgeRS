use std::io::{self, Read, Write};
use std::time::Duration;

use anyhow::{Context, Result};
use serialport::SerialPort;

use crate::detect;

pub fn run() -> Result<()> {
    let port = detect::first_esp_port()?;
    println!("monitoring {} ({} baud). Press Ctrl+C to exit.", port.name, 115_200);

    let mut serial: Box<dyn SerialPort> = serialport::new(&port.name, 115_200)
        .timeout(Duration::from_millis(200))
        .open()
        .with_context(|| format!("failed to open serial port {}", port.name))?;

    let mut stdout = io::stdout();
    let mut buf = [0u8; 512];
    loop {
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
}
