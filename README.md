# FlashForgeRS

Firmware deployment and hardware onboarding for Espressif ESP32
microcontrollers (ESP32-C6, ESP32-C5, ESP32-S3, ESP32-P4, and the rest of
the family). A local-first Rust CLI that diagnoses why a new board will not
flash, plus a zero-install Web Serial installer that flashes a demo binary
straight from the browser.

Built for developers who touch new silicon for the first time and lose an
hour to a charge-only USB cable, a missing `dialout` group, or a port held
open by a forgotten serial monitor.

## What it does today (v0.1.0 scaffold)

- `flashforge info` scans USB serial ports, flags Espressif-native devices
  (VID 0x303A) and common USB-UART bridges (CP210x, CH340, FTDI), and tells
  you exactly what the OS sees.
- `flashforge doctor` checks host-side readiness on Windows 11 and Linux
  and prints a plain-English fix for every problem it finds.
- `--simulate` runs both commands against a simulated ESP32-C6, so anyone
  can try the full workflow with no hardware at all.
- Chip identification, firmware flashing, and serial monitoring land in
  Phase 2 on top of the `espflash` backend. See the roadmap in
  [DX-NOTES.md](DX-NOTES.md) and [VIDEO-SCRIPT.md](VIDEO-SCRIPT.md) for the
  running build log.

## Quickstart

There is no prebuilt release yet. The first tagged release will attach
Windows and Linux binaries built by CI; until then, build from source:

1. Install Rust from [rustup.rs](https://rustup.rs) (on Windows, accept the
   Visual Studio C++ Build Tools when the installer offers them).
2. `cargo install --path .` (or `cargo run --` from a checkout).
3. Run `flashforge --simulate doctor`. With a board plugged in, run
   `flashforge doctor` for real diagnostics.

## Verified on hardware

Nothing yet. Each board we physically plug in and test gets a dated entry
here with the host OS. The tool aims to support any ESP32-family chip
through automatic bootloader detection; this section only ever lists what
was actually benched.

## Repository layout

- `src/` the Rust CLI (`info`, `doctor`, `flash`, `monitor`, `--simulate`)
- `web/` browser-based Web Serial installer (GitHub Pages hostable)
- `docs/` architecture notes and the hardware bring-up contract
- `DX-NOTES.md`, `VIDEO-SCRIPT.md` the shipped developer-experience audit
  and walkthrough script

## Building from source

`cargo build --release`. The release binary lands at
`target/release/flashforge` (`flashforge.exe` on Windows).

## License

MIT. Corporate and enterprise use is explicitly welcome.
