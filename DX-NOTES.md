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

## 3. Summary Table

| Date | Area (tool/SDK/OS) | Cost | One-line fix |
|------|--------------------|------|--------------|
| 2026-12-12 | Windows, Git Bash, Rust PATH | 5 min | Call cargo by absolute path; verify the MSVC linker by install location |

---

## 4. Recommendations for the Vendor or Maintainer

- The Rust installer could offer to refresh the PATH of already-open
  terminals, or at least print a warning naming which running shells will
  not see cargo until restarted.
- Espressif and dev-board vendors could ship a one-page "first flash in 60
  seconds" card with each board that names the VID/PID the board will
  present and the one driver it needs. FlashForgeRS aims to be that card in
  software form.

---

*Last updated: 2026-12-12.*
