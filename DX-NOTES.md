# DX-NOTES.md — FlashForgeRS Developer Experience & Friction Log

> **SHIPPED DOCUMENT.** Part of the mandatory deliverable bundle. This is
> the honest record of what hurt during the build and exactly how it got
> fixed. One entry per friction event worth 15 minutes or more, written the
> day it happened.

---

## 1. Entry format

```
### DATE — FRICTION_TITLE
- **Observed:** what actually happened, with the exact error text
- **Cost:** how long it burned, in minutes or hours
- **Root cause:** why the friction exists
- **Fix:** the exact command, config change, or code change
- **Status:** open / fixed / upstream-bug-reported
```

---

## 2. Friction Log (newest first)

### 2026-12-12 — Onboard LED needed the addressable-RGB protocol and the right GPIO
- **Observed:** after the browser flash, no LED blinked although telemetry
  streamed. Plain-GPIO toggling on GPIO 8 could never light the LED, and
  the C5 devkit actually drives its RGB LED from GPIO 27 (user guide), not
  GPIO 8 (that is the C6 devkit pin).
- **Cost:** about 25 minutes across diagnosis, an API mismatch, and a
  rebuild.
- **Root cause:** two assumptions, both mine: that the onboard LED was a
  dumb GPIO LED, and that its pin matched the C6 devkit. The board runs an
  addressable WS2812-style part, so the firmware now uses Espressif's
  led_strip component (pinned in idf_component.yml) over the RMT
  peripheral, alternating dim red/green.
- **Fix:** firmware/main/main.c rewritten against led_strip 3.1.1 (the 3.x
  config struct changed: max_leds, color_component_format with
  LED_STRIP_COLOR_COMPONENT_FMT_GRB); Kconfig default moved to GPIO 27 with
  per-board help text. Rebuilt, reflashed at 0x10000, web/firmware/app.bin
  refreshed. Owner confirmed the LED alternates red/green once per second.
- **Status:** fixed and hardware-confirmed.
- **Bonus finding:** esptool-js's hard reset plus closing the Chrome tab
  leaves the board held in reset (same L28 line latch as the CLI path); the
  installer's "unplug and replug" hint covers it, and the CLI reset pulse
  recovers it.

### 2026-12-12 — Board went silent after partial flash: three layered causes, ~50 minutes
- **Observed:** after flashing a new ESP-IDF v6.1 bootloader to an ESP32-C5
  (16 MB flash, native USB), every subsequent tool failed: espflash reported
  "Error while connecting to device", esptool reported "Failed to connect
  to ESP32-C5: No serial data received", and after a manual reset pulse,
  "Failed to start stub flasher. Unexpected response: b''". The board
  printed nothing until the reset lines were toggled explicitly.
- **Cost:** about 50 minutes of diagnosis across espflash and esptool.
- **Root cause:** three separate problems stacked. (1) The project was
  built with idf.py's default 2 MB flash size, so the new bootloader
  rejected the existing partition table at boot:
  `flash_parts: partition 2 invalid - offset 0x10000 size 0x200000 exceeds flash chip size 0x200000`,
  and the chip sat in a silent boot loop. (2) On Windows, closing the COM
  port leaves the USB-Serial-JTAG modem control lines in their last state;
  after a hard reset the RTS line was left asserted, holding the chip in
  reset with no output. (3) The flasher stub would not start on this
  board/OS combination in the bad state; flashing without the stub
  (esptool `--no-stub`) worked immediately.
- **Fix:** set `CONFIG_ESPTOOLPY_FLASHSIZE_16MB=y` in sdkconfig.defaults to
  match the benched chip; rebuild; reflash all three images. In the Rust
  tool: deassert DTR and pulse RTS before every sync, retry the connection
  with `use_stub=false` fallback, and deassert DTR/RTS before dropping the
  port after an operation so the board is never left held in reset.
- **Status:** fixed. Residual risk: monitor exit by Ctrl+C terminates the
  process without the line-release step; a board left silent after killing
  a monitor session recovers with a physical replug or any flashforge
  command (the connect path now pulses the reset line).

### 2026-12-12 — `cargo: command not found` in a Git Bash shell with a working Rust install
- **Observed:** toolchain verification ran `cargo --version` in Git Bash and
  got `command not found`, even though the machine has a complete Rust
  install at `%USERPROFILE%\.cargo\bin`.
- **Cost:** about 5 minutes.
- **Root cause:** the Rust installer adds `%USERPROFILE%\.cargo\bin` to the
  user PATH, but long-running shells started before the install, and some
  agent shells, never pick it up. `where link.exe` in the same shell also
  surfaced Git's own `usr/bin/link.exe` (the file-linking utility) ahead of
  any MSVC linker, a classic false positive.
- **Fix:** call cargo by absolute path (`$USERPROFILE/.cargo/bin/cargo`) and
  confirm the MSVC linker by its real install location under
  `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`, not by
  PATH lookup.
- **Status:** fixed (process fix; a candidate for the master LESSONS file).

---

### 2026-12-12 — CI release build failed on libudev-sys: stock Ubuntu runners lack libudev headers

- **Symptom:** first tag-triggered release run failed on ubuntu-latest;
  `libudev-sys v0.1.4` build script panicked: "Package 'libudev' not
  found" in the pkg-config search path. Windows job was cancelled as a
  consequence; no release was created.
- **Cause:** `serialport` links against libudev on Linux. A stock
  ubuntu-latest image ships the runtime library but not `libudev-dev`
  (headers and `.pc` file), so the `-sys` crate cannot build.
- **Fix:** install `libudev-dev` and `pkg-config` in the workflow before
  `cargo build`, guarded by `if: runner.os == 'Linux'` so Windows stays
  untouched. Cost about 20 minutes including the re-run.
- **Status:** fixed.

---

### 2026-12-12 — monitor exited by Ctrl+C left the board held in reset (WS2812 keeps its last color)

- **Symptom:** after killing a `flashforge monitor` session (Ctrl+C or
  closing the terminal), the board went silent: no telemetry, and the
  onboard RGB LED sat stuck on solid red instead of alternating
  red/green. The flashed firmware was intact; the chip was simply held
  in reset by the still-asserted DTR/RTS lines.
- **Cause:** on the Espressif USB-Serial-JTAG Windows driver the modem
  lines keep their last state when the port handle closes. monitor's
  read loop never handled the interrupt, so the default Ctrl+C handler
  terminated the process without running the line-release step every
  other command runs on exit.
- **Fix:** monitor now installs a `ctrlc` handler (crate was already in
  the tree via espflash; no new transitive deps), breaks the read loop
  within the 200 ms read timeout, drops the port, and calls the shared
  `release_lines` helper before exiting. Verified on the bench ESP32-C5
  with a real console control event: exit code 0, "port closed cleanly",
  board still answering afterwards. Shipped in v0.1.1.
- **Status:** fixed.

---

## 3. Summary Table

| Date | Area (tool/SDK/OS) | Cost | One-line fix |
|------|--------------------|------|--------------|
| 2026-12-12 | ESP-IDF led_strip + board pinout | ~25 min | RGB LED needs the WS2812 protocol and the vendor's actual GPIO (27 on C5-DevKitC-1, not 8) |
| 2026-12-12 | ESP-IDF + Windows + ESP32-C5 native USB | ~50 min | Match flash size in sdkconfig; pulse RTS before sync; deassert lines before port close; keep a no-stub fallback |
| 2026-12-12 | Windows, Git Bash, Rust PATH | 5 min | Call cargo by absolute path; verify the MSVC linker by install location |
| 2026-12-12 | GitHub Actions, Rust serialport on ubuntu-latest | ~20 min | Install libudev-dev and pkg-config on the Linux runner before cargo build |
| 2026-12-12 | flashforge monitor Ctrl+C exit on Windows | ~40 min | Handle the signal, drop the port, run release_lines before exit (v0.1.1) |

---

## 4. Recommendations for the Vendor or Maintainer

- The Rust installer could offer to refresh the PATH of already-open
  terminals, or at least print a warning naming which running shells will
  not see cargo until restarted.
- Espressif and dev-board vendors could ship a one-page "first flash in 60
  seconds" card with each board that names the VID/PID the board will
  present and the one driver it needs. FlashForgeRS aims to be that card in
  software form.

Concrete proposals that came out of today's log:

- `idf.py` could default the flash size to the size it reads from the
  connected chip during `set-target` or first build, instead of a fixed
  2 MB default that produces a bootloader incompatible with the partition
  table already on common 16 MB dev boards.
- esptool could detect the held-in-reset condition (no serial data, DTR/RTS
  both asserted at open) and suggest the fix, rather than a generic
  "troubleshooting" link.
- The USB-Serial-JTAG Windows driver could deassert modem control lines on
  port close, matching developer expectation that closing a terminal
  releases the board.

---

*Last updated: 2026-12-12.*
