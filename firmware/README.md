# FlashForgeRS Reference Firmware

Blink an onboard LED and emit structured serial telemetry once per second,
so a new board can prove end-to-end communication (flash, boot, UART)
within a minute of unboxing.

## Layout

- `main/` the application (LED blink + JSON telemetry on UART0)
- `sdkconfig.defaults` project defaults (115200 baud)

## Build

From an ESP-IDF v6.1 environment:

```bash
idf.py set-target esp32c5
idf.py build
```

Artifacts in `build/`: `bootloader/bootloader.bin` (flash at 0x2000),
`partition_table/partition-table.bin` (flash at 0x8000),
`build/flashforge_ref.bin` (flash at 0x10000). Offsets come from
`build/flash_args` and are chip-family dependent.

## Telemetry format

One JSON object per second on UART0 at 115200:

```
{"event":"telemetry","seq":12,"uptime_ms":12400,"chip":"esp32-c5","led":true,"free_heap":123456}
```

`led` mirrors the GPIO state so the blink is verifiable over the wire, not
just visually.
