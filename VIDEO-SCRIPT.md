# VIDEO-SCRIPT.md — FlashForgeRS 4-5 Minute Walkthrough Script

> **SHIPPED DOCUMENT.** Part of the mandatory deliverable bundle. Target:
> YouTube (@joekyser), 4 to 5 minutes, high signal density. Assembled from
> "Demo material" notes in `PROGRESS.md`, never from memory. Sections marked
> PENDING are not yet recordable because the code they show has not shipped.

---

## Timing budget

| Segment | Time | Goal |
|---------|------|------|
| A. The problem | 0:00-0:20 | A developer feels the bring-up pain immediately |
| B. Architecture and code walkthrough | 0:20-2:00 | Show systems-level depth |
| C. Live demo | 2:00-4:20 | Run the real thing, including `--simulate` |
| D. Takeaways | 4:20-4:50 | What was learned, what the viewer can reuse |

---

## A. The problem (0:00-0:20)

You unbox a new ESP32 board, plug it in, and nothing works. No port shows
up, or it shows up and every flash fails, and the error messages assume you
already know what a CP210x is and whether you are in the dialout group.

> Rough cut: "New silicon, first hour, worst hour. FlashForgeRS exists to
> make that hour take two minutes."

---

## B. Architecture and code walkthrough (0:20-2:00)

The tool is split into three layers. A USB discovery layer scans serial
ports and classifies them: Espressif-native USB (VID 0x303A), the common
USB-UART bridges (Silicon Labs CP210x, WCH CH340, FTDI), or something
unrecognized. A host diagnostics layer runs platform-specific checks and
translates every failure into the exact fix: install this driver, add your
user to dialout, close the program holding the port. A flashing layer on
top of the battle-tested `espflash` backend handles the ESP serial protocol
itself, so our code focuses on the friction around the protocol instead of
reimplementing it.

Points that must land:
- Key decision: wrap `espflash` rather than hand-roll the ESP flashing
  protocol. Protocol correctness is table stakes and already solved; the
  value here is everything the protocol does not tell you.
- Where the hard parts live: USB VID/PID classification on Windows, where
  the same chip presents through three different bridge chips depending on
  the board vendor.
- Empathy point: a charge-only USB cable presents exactly like a missing
  driver. The tool must say that out loud instead of letting you chase
  drivers for an hour.

Shot list:
1. Repo structure, `src/detect.rs` on screen, VID table visible.
2. `src/doctor.rs` platform branches side by side.
3. The `--simulate` module next to the real path, showing one code path
   serving hardware owners and reviewers without hardware.

---

## C. Live demo (2:00-4:20)

1. Clone the repo, `cargo run -- --simulate doctor`. This is the path a
   reviewer with no hardware takes, and it must work on the first try.
2. PENDING: plug in a physical board, run `flashforge doctor` on Windows
   11, show a real failure case and its printed fix.
3. PENDING: flash the reference firmware binary through the Web Serial
   installer in Chrome, no local toolchain installed.
4. PENDING: same board on Ubuntu 24.04, showing the dialout group fix in
   action.

Demo moments sourced from PROGRESS.md "Demo material":
- PENDING: first physical board detection (date and chip will be recorded
  when it happens).

---

## D. Takeaways (4:20-4:50)

Hardware bring-up friction is almost never the chip's fault; it is cables,
drivers, groups, and ports held open by other programs. A tool that names
the actual problem in plain language saves a developer hour on every new
board, and that compounds across a whole team touching new silicon
regularly. Everything here is local-first and MIT licensed.

End with where the code lives: github.com/bigjoe420/FlashForgeRS

---

## Production notes

- Record the live demo first; a demo that only works on take 7 is a bug
  report.
- No personal paths in prompts or tabs.
- Re-verify every command against the shipped code the day of recording.

*Last updated: 2026-12-12. Segments marked PENDING are gated on Phase 2
code (physical detection, flashing, Web Serial installer).*
