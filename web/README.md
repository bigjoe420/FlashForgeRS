# Web Serial installer

Zero-install firmware flashing from the browser (Chrome or Edge on
desktop). Hostable on GitHub Pages; also works from `python -m http.server`
or any static file server on `localhost`.

## Layout

- `index.html` the installer: connect, flash all three images with MD5
  verification, hard reset.
- `firmware/` the reference firmware images and `manifest.json` (file
  plus flash offset). Offsets match the ESP32-C5 build: bootloader 0x2000,
  partition table 0x8000, app 0x10000. They differ per chip family; a
  multi-board release ships one manifest per board.
- `vendor/esptool-js.bundle.js` esptool-js 0.7.1 (Apache-2.0), vendored
  so the installer works offline and pins a reviewed version.

## Refreshing the bundled firmware

After rebuilding the reference firmware (`tools/build_firmware.ps1` in
`firmware/`), copy the new images:

```powershell
Copy-Item ..\firmware\build\bootloader\bootloader.bin firmware\bootloader.bin
Copy-Item ..\firmware\build\partition_table\partition-table.bin firmware\partition-table.bin
Copy-Item ..\firmware\build\flashforge_ref.bin firmware\app.bin
```

## Local test

Serve the `web/` directory over HTTP (Web Serial requires a secure
context; localhost counts):

```bash
cd web
python -m http.server 8000
```

Open http://localhost:8000, plug in a board, click Connect.
