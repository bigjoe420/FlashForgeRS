# FlashForgeRS

Firmware deployment and hardware onboarding for Espressif ESP32
microcontrollers (ESP32-C6, ESP32-C5, ESP32-S3, ESP32-P4, and the rest of
the family). A local-first Rust CLI that diagnoses why a new board will not
flash, plus a zero-install Web Serial installer that flashes a demo binary
straight from the browser.

Built for developers who touch new silicon for the first time and lose an
hour to a charge-only USB cable, a missing `dialout` group, or a port held
open by a forgotten serial monitor.

## Screenshots

`flashforge doctor` against a real ESP32-C5 on Windows 11:

![flashforge doctor checking host readiness for a connected ESP32-C5](docs/screenshots/cli-doctor.png)

The Web Serial installer after connecting to the same board (browser
screenshot, Chrome on Windows 11):

![Web Serial installer connected to an ESP32-C5, chip detection log](docs/screenshots/web-installer-connected.png)

The same installer after flashing the reference firmware, verified by MD5
readback:

![Web Serial installer finished flashing, MD5-verified, board hard reset](docs/screenshots/web-installer-flashed.png)

## What it does

- `flashforge info` scans USB serial ports, flags Espressif-native devices
  (VID 0x303A) and common USB-UART bridges (CP210x, CH340, FTDI), then
  connects through the `espflash` backend and reads the real chip
  identity: family, revision, flash size, crystal, and MAC address.
- `flashforge doctor` checks host-side readiness on Windows 11 and Linux
  and prints a plain-English fix for every problem it finds.
- `flashforge flash <bundle.zip>` writes a whole firmware bundle in one
  command, reading the offsets from the zip's own `manifest.json` or
  `flash_args`; `flashforge flash <image.bin> --addr 0x10000` writes a
  single image with progress output and a re-runnable failure path.
  Uses the `espflash` flashing protocol implementation.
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

### Fastest path: flash from the browser (no install at all)

Open the installer in Chrome or Edge on desktop:
[bigjoe420.github.io/FlashForgeRS](https://bigjoe420.github.io/FlashForgeRS/).
Plug in the board, click **1. Connect board**, pick the serial port, then
click **2. Flash reference firmware**. When the log ends with
"flash complete, verified by MD5 readback", the board blinks its LED and
prints one JSON telemetry line per second at 115200 baud. There is
nothing to install and nothing to configure.

### CLI path

Prebuilt binaries for Windows and Linux are attached to the
[latest release](https://github.com/bigjoe420/FlashForgeRS/releases/latest):
download `flashforge-windows-x86_64.exe` or `flashforge-linux-x86_64`.

On first run, Windows may show a SmartScreen "unknown publisher" prompt
because the binary is not signed; click "More info" then "Run anyway".

Try it with no hardware:

```
flashforge --simulate doctor
```

With a board plugged in:

```
flashforge doctor    # host-side checks and plain-English fixes
flashforge info      # chip family, revision, flash size, MAC
```

To flash the reference firmware from the CLI, download
`demo-firmware.zip` from the release page and run one command (the zip
carries its own offsets, nothing to type):

```
flashforge flash demo-firmware.zip
flashforge monitor   # watch the JSON telemetry stream
```

Flashing any ESP-IDF build output works the same way: zip the build's
`flash_args` file together with the images it names, then point
`flashforge flash` at the zip. Single images still work with
`flashforge flash app.bin --addr 0x10000`, using the offsets from the
firmware's `flash_args` or build log.

To build from source:

1. Install Rust from [rustup.rs](https://rustup.rs) (on Windows, accept the
   Visual Studio C++ Build Tools when the installer offers them).
2. `cargo install --path .` (or `cargo run --` from a checkout).

## Verified on hardware

| Date | Board | Host | Result |
|------|-------|------|--------|
| 2026-12-12 | ESP32-C5, 16 MB flash, native USB | Windows 11 | `info` read chip, revision v1.0, MAC, flash size; `flash` wrote and verified images (app reflash matched, nothing rewritten); `monitor` streamed the reference firmware's JSON telemetry once per second; Web Serial installer in Chrome connected, wrote all three images (~1.2 s), MD5-verified, hard reset; onboard RGB LED confirmed alternating red/green via the WS2812 driver on GPIO 27 |
| 2026-12-13 | ESP32-P4 dev board (P4 main SoC, ESP32-C5 radio, native USB), 16 MB | Windows 11 | blind identification: `info` reported ESP32-P4 revision v1.0, 16 MB flash, 40 MHz crystal with no prior knowledge of the board, later confirmed against the physical hardware; `doctor` host checks passed |
| 2026-12-13 | ESP32-P4 revision v1.3, 16 MB, native USB | Windows 11 | P4-target reference firmware built and flashed (bootloader, partition table, app all written and read back by `flash` v0.1.2); chip identification verified. JSON telemetry not confirmed on this unit: its USB link drops intermittently while attached (board-side issue, reproduced outside FlashForge) |
| 2026-12-13 | ESP32-D0WD-V3 (revision v3.1), 4 MB flash, behind a WCH CH340 USB-UART bridge (COM9) | Windows 11 | full cycle on a bridged board with v0.1.2: `flash` auto-selected the single bridge port, wrote bootloader/partition/app for the esp32 target; chip-mismatch guard verified live (a C5-marked image was refused against the connected ESP32 with a plain-English error); `monitor` streamed `{"event":"telemetry",...}` once per second with `"chip":"esp32"`; onboard LED confirmed alternating; `doctor` after a force-killed monitor reported the host ready (board not left in reset) |
| 2026-12-14 | ESP32-S3-N16R8 module, 16 MB flash, behind a WCH CH343 USB-UART bridge (COM11) | Windows 11 | blind identification: `info` reported ESP32-S3 revision 0.2, 16 MB flash, 40 MHz crystal, MAC `ac:27:6e:a3:04:78`; S3-target reference firmware built with LED GPIO 38 and flashed at the S3 build offsets (bootloader `0x0`, partition table `0x8000`, app `0x10000`); `monitor` streamed `{"event":"telemetry",...}` once per second with `"chip":"esp32-s3"`; owner confirmed the faint green app LED blinks while the red power/status LED stays solid |

The tool aims to support any ESP32-family chip through automatic bootloader
detection; this section only ever lists what was actually benched.

## Repository layout

- `src/` the Rust CLI (`info`, `doctor`, `flash`, `monitor`, `--simulate`)
- `firmware/` reference ESP-IDF firmware (blink + serial telemetry)
- `web/` browser-based Web Serial installer with bundled firmware images
- `docs/` architecture notes and README screenshots
- `tests/` test fixtures (regenerate per `tests/README.md`)

## Building from source

`cargo build --release`. The release binary lands at
`target/release/flashforge` (`flashforge.exe` on Windows).

## License

MIT. Corporate and enterprise use is explicitly welcome.
