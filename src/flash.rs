use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use espflash::target::ProgressCallbacks;

use crate::{chip, detect};

struct CliProgress {
    total: usize,
    last_pct: u8,
}

impl CliProgress {
    fn new() -> Self {
        Self { total: 0, last_pct: 0 }
    }
}

impl ProgressCallbacks for CliProgress {
    fn init(&mut self, addr: u32, total: usize) {
        self.total = total;
        self.last_pct = 0;
        println!("writing at 0x{addr:08X} in {total} block(s)");
    }

    fn update(&mut self, current: usize) {
        if self.total == 0 {
            return;
        }
        let pct = (current * 100 / self.total) as u8;
        if pct >= self.last_pct + 10 || pct == 100 {
            self.last_pct = pct;
            println!("  {pct}%");
        }
    }

    fn verifying(&mut self) {
        println!("verifying written data");
    }

    fn finish(&mut self, skipped: bool) {
        if skipped {
            println!("content already matched, nothing written");
        } else {
            println!("flash complete");
        }
    }
}

pub fn run(path: &Path, addr: u32) -> Result<()> {
    let data = fs::read(path)
        .with_context(|| format!("cannot read firmware image {}", path.display()))?;
    let size = data.len();
    if size == 0 {
        anyhow::bail!("{} is empty, refusing to flash a zero-byte image", path.display());
    }
    if size % 4 != 0 {
        println!("note: image size {size} is not a multiple of 4, it will be padded");
    }

    let port = detect::first_esp_port()?;
    println!("target: {} ({})", port.name, port.detail);
    println!("image:  {} ({} bytes) at 0x{addr:08X}", path.display(), size);
    println!("connecting at 115200, then 921600 for the transfer...");

    let mut flasher = chip::connect(&port)?;
    let result = flasher
        .write_bin_to_flash(addr, &data, &mut CliProgress::new())
        .map_err(|err| {
            anyhow::anyhow!("flash failed: {err}. The chip was left in a defined state; rerun the command to retry.")
        });
    drop(flasher);
    chip::release_lines(&port.name);
    result
}
