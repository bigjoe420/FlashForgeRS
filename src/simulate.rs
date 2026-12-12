use anyhow::Result;

const SIM_MAC: &str = "84:F7:03:1A:2B:3C";

pub fn info() -> Result<()> {
    println!("Simulated board (--simulate, no hardware attached):");
    println!("  Chip:        ESP32-C6 (simulated)");
    println!("  MAC:         {SIM_MAC}");
    println!("  Flash size:  8 MB (simulated)");
    println!("  Port:        SIM-COM1");
    println!();
    println!("A real run of `flashforge info` prints the same fields for a");
    println!("physically connected board, discovered via espflash chip detection.");
    Ok(())
}

pub fn doctor() -> Result<()> {
    println!("doctor (simulated board attached on SIM-COM1):");
    println!("  ok:    chip answered on the simulated port");
    println!("  ok:    bootloader entry sequence succeeded");
    println!("  ok:    host user has write access to the simulated port");
    println!();
    println!("With a real board, doctor runs these checks against the actual");
    println!("host OS and prints a plain-English fix for each failure it finds.");
    Ok(())
}
