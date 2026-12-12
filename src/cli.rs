use clap::{Parser, Subcommand};

fn parse_addr(s: &str) -> Result<u32, String> {
    let (digits, radix) = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .map(|d| (d, 16))
        .unwrap_or((s, 10));
    u32::from_str_radix(digits, radix).map_err(|e| e.to_string())
}

#[derive(Parser)]
#[command(
    name = "flashforge",
    version,
    about = "Firmware deployment and hardware onboarding for Espressif ESP32 microcontrollers"
)]
pub struct Cli {
    /// Run against a simulated board, no hardware required
    #[arg(long, global = true)]
    pub simulate: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Detect connected ESP32 boards and print what was found
    Info,
    /// Check host-side readiness (drivers, permissions, port state) and
    /// print plain-English fixes for anything blocking a flash
    Doctor,
    /// Flash a firmware binary to the connected board
    Flash {
        path: std::path::PathBuf,
        /// Flash offset address, decimal or 0x-prefixed hex
        /// (e.g. 0x10000 for an app image). Defaults to 0.
        /// Use the offsets from the firmware's flash_args or build log.
        #[arg(long, default_value = "0x0", value_parser = parse_addr)]
        addr: u32,
    },
    /// Open a live serial monitor on the connected board (Phase 2)
    Monitor,
}
