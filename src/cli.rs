use clap::{Parser, Subcommand};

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
    /// Flash a firmware binary to the connected board (Phase 2)
    Flash { path: std::path::PathBuf },
    /// Open a live serial monitor on the connected board (Phase 2)
    Monitor,
}
