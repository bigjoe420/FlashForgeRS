use anyhow::Result;

use crate::detect;

pub fn run() -> Result<()> {
    let found = detect::scan()?;
    if found.is_empty() {
        println!("doctor: no serial ports detected.");
        print_platform_hints();
        return Ok(());
    }

    let mut problems = 0usize;
    for port in &found {
        println!("{}: {}", port.name, port.detail);
        if port.detail.contains("CP210x") {
            println!("  ok: Silicon Labs CP210x usually ships with a signed Windows driver;");
            println!("  if the port disappears after plugging the board, reinstall the");
            println!("  CP210x driver from the Silicon Labs site.");
        }
        if port.detail.contains("CH340") {
            println!("  ok: WCH CH340 driver is bundled with Windows 11; on Linux, the");
            println!("  ch341 driver is in the mainline kernel. If absent, install the");
            println!("  WCH driver package.");
        }
    }

    #[cfg(target_os = "linux")]
    {
        problems += linux_checks(&found)?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        println!();
        println!("Platform checks for Windows:");
        let esp = found.iter().any(|p| p.is_esp);
        if esp {
            println!("  ok: an Espressif-native USB device is visible to the OS.");
            println!("  If flashing fails with 'access denied', another program");
            println!("  (Arduino IDE, a serial monitor) is holding the port. Close it.");
        } else if found.iter().any(|p| p.is_bridge) {
            println!("  ok: a USB-UART bridge (CP210x/CH340/FTDI) is visible; the");
            println!("  ESP32 behind it is handled the same way. If flashing fails,");
            println!("  close any serial monitor and check the cable and driver.");
        } else {
            problems += 1;
            println!("  warn: no Espressif VID (0x303A) device and no known");
            println!("  USB-UART bridge seen. If nothing at all appears, suspect");
            println!("  the cable or a missing driver.");
        }
    }

    println!();
    if problems == 0 {
        println!("doctor: host looks ready for bring-up.");
    } else {
        println!("doctor: {problems} issue(s) above need attention before flashing.");
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn linux_checks(found: &[detect::FoundPort]) -> Result<usize> {
    let mut problems = 0usize;
    println!();
    println!("Platform checks for Linux:");
    let groups = std::process::Command::new("id").arg("-Gn").output();
    let in_dialout = match groups {
        Ok(out) => String::from_utf8_lossy(&out.stdout).contains("dialout"),
        Err(_) => false,
    };
    if !in_dialout {
        problems += 1;
        println!("  fail: your user is not in the 'dialout' group, so /dev/ttyUSB*");
        println!("  ports are not writable. Fix:");
        println!("    sudo usermod -a -G dialout $USER");
        println!("  then log out and back in.");
    } else {
        println!("  ok: user is in the dialout group.");
    }
    let has_udev = std::path::Path::new("/etc/udev/rules.d")
        .read_dir()
        .map(|mut d| d.any(|e| e.map(|e| e.file_name().to_string_lossy().contains("esp") || e.file_name().to_string_lossy().contains("usb")).unwrap_or(false)))
        .unwrap_or(false);
    if !has_udev {
        println!("  note: no obvious udev rules for Espressif devices in");
        println!("  /etc/udev/rules.d. Native USB (0x303A) flashing usually works");
        println!("  without them; add rules only if you hit permission errors.");
    }
    if found.iter().any(|p| p.is_esp) {
        println!("  ok: an Espressif-native USB device is visible.");
    }
    Ok(problems)
}

fn print_platform_hints() {
    #[cfg(target_os = "linux")]
    println!("Hint: on Linux, serial ports live under /dev/ttyUSB* or /dev/ttyACM* and your user must be in the 'dialout' group.");
    #[cfg(not(target_os = "linux"))]
    println!("Hint: open Device Manager, plug the board in, and watch which COM port appears.");
}
