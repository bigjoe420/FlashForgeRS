# Test fixtures

`smoke-payload.bin` is generated, not committed (`.bin` files are build
artifacts). To regenerate the flash smoke-test payload:

```bash
python -c "open('tests/smoke-payload.bin','wb').write(bytes(range(256))*32)"
```

It is an 8 KB patterned binary used only to prove the write-and-verify
flash path against a physical board. It is not firmware and will not boot;
the reference firmware replaces it in a later milestone.
