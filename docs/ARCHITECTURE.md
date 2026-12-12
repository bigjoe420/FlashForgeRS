# Architecture

FlashForgeRS is three layers over one principle: the ESP flashing protocol
is solved, the friction around it is not.

## Layers

1. **Discovery (`src/detect.rs`)** enumerates serial ports and classifies
   each one: Espressif-native USB (VID 0x303A), USB-UART bridges (CP210x
   0x10C4, CH340 0x1A86, FTDI 0x0403), or unknown. No hardcoded board list;
   anything the OS exposes as a serial port is a candidate.

2. **Host diagnostics (`src/doctor.rs`)** runs platform-specific readiness
   checks. Windows: driver presence hints, port-held-open guidance. Linux:
   `dialout` group membership, udev rules presence. Every finding prints
   the fix, not just the failure.

3. **Flashing (Phase 2, `espflash` backend)** handles chip detection
   (family, MAC, flash size), image flashing, and serial monitoring. We
   deliberately do not reimplement the ESP serial protocol; we depend on
   `espflash` and concentrate our code on diagnostics and user experience.

## Simulation

`--simulate` routes `info` and `doctor` through `src/simulate.rs`, a canned
ESP32-C6. It exists so reviewers without hardware can exercise the full
workflow, and so UI and output formatting can be developed and tested on
CI machines with no serial ports.

## Web installer

`web/` hosts a static page (GitHub Pages compatible) using the Web Serial
API and esptool-js to flash a bundled reference firmware binary from
Chrome or Edge. It is the zero-toolchain path for users who only want to
run the demo binary.

## Error handling policy

No `.unwrap()` on production paths; every subcommand returns `anyhow::Result`
and the binary exits non-zero with a plain-language message on failure.
