# FlashForgeRS

Firmware deployment and hardware onboarding for Espressif ESP32
microcontrollers (ESP32-C6, ESP32-C5, ESP32-S3, ESP32-P4, and the rest of
the family). A local-first Rust CLI that diagnoses why a new board will not
flash, plus a zero-install Web Serial installer that flashes a demo binary
straight from the browser.

Built for developers who touch new silicon for the first time and lose an
hour to a charge-only USB cable, a missing `dialout` group, or a port held
open by a forgotten serial monitor.

## What it does

- `flashforge info` scans USB serial ports, flags Espressif-native devices
  (VID 0x303A) and common USB-UART bridges (CP210x, CH340, FTDI), then
  connects through the `espflash` backend and reads the real chip
  identity: family, revision, flash size, crystal, and MAC address.
- `flashforge doctor` checks host-side readiness on Windows 11 and Linux
  and prints a plain-English fix for every problem it finds.
- `flashforge flash <image.bin>` writes a firmware binary to the connected
  board at a chosen offset (`--addr`, decimal or hex like `0x10000`) with
  progress output and a re-runnable failure path. Uses the `espflash`
  flashing protocol implementation.
- `flashforge monitor` streams the board's serial output until you press
  Ctrl+C.
- `--simulate` runs `info` and `doctor` against a simulated ESP32-C6, so
  anyone can try the full workflow with no hardware at all.
- `firmware/` holds the reference ESP-IDF firmware: it blinks an onboard
  LED and emits one JSON telemetry line per second, verified end to end on
  an ESP32-C5 (see "Verified on hardware").
- `web/` is the browser installer: open it, click Connect, and it flashes
  the reference firmware over Web Serial with MD5 verification, no local
  toolchain at all.

## Quickstart

There is no prebuilt release yet. The first tagged release will attach
Windows and Linux binaries built by CI; until then, build from source:

1. Install Rust from [rustup.rs](https://rustup.rs) (on Windows, accept the
   Visual Studio C++ Build Tools when the installer offers them).
2. `cargo install --path .` (or `cargo run --` from a checkout).
3. Run `flashforge --simulate doctor`. With a board plugged in, run
   `flashforge doctor` and `flashforge info` for real diagnostics.

## Verified on hardware

| Date | Board | Host | Result |
|------|-------|------|--------|
| 2026-12-12 | ESP32-C5, 16 MB flash, native USB | Windows 11 | `info` read chip, revision v1.0, MAC, flash size; `flash` wrote and verified images (app reflash matched, nothing rewritten); `monitor` streamed the reference firmware's JSON telemetry once per second; Web Serial installer in Chrome connected, wrote all three images (~1.2 s), MD5-verified, hard reset; onboard RGB LED confirmed alternating red/green via the WS2812 driver on GPIO 27 |

The tool aims to support any ESP32-family chip through automatic bootloader
detection; this section only ever lists what was actually benched.

## Repository layout

- `src/` the Rust CLI (`info`, `doctor`, `flash`, `monitor`, `--simulate`)
- `firmware/` reference ESP-IDF firmware (blink + serial telemetry)
- `web/` browser-based Web Serial installer with bundled firmware images
- `docs/` architecture notes
- `DX-NOTES.md`, `VIDEO-SCRIPT.md` the shipped developer-experience audit
  and walkthrough script
- `tests/` test fixtures (regenerate per `tests/README.md`)

## Building from source

`cargo build --release`. The release binary lands at
`target/release/flashforge` (`flashforge.exe` on Windows).

## License

MIT. Corporate and enterprise use is explicitly welcome.
