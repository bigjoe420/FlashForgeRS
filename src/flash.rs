use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use espflash::flasher::Flasher;
use espflash::target::{Chip, ProgressCallbacks};

use crate::{chip, detect};

pub(crate) struct CliProgress {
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
    let result = write_image(&mut flasher, addr, &data, &path.display().to_string());
    drop(flasher);
    chip::release_lines(&port.name);
    result
}

/// Write one image through an already-connected flasher: chip guard,
/// progress, and the re-runnable failure message. Shared by the single
/// image path and the zip bundle path.
pub(crate) fn write_image(flasher: &mut Flasher, addr: u32, data: &[u8], label: &str) -> Result<()> {
    check_image_chip(data, flasher.chip())?;
    println!("{label}: flashing at 0x{addr:08X} ({} bytes)", data.len());
    flasher
        .write_bin_to_flash(addr, data, &mut CliProgress::new())
        .map_err(|err| {
            anyhow::anyhow!("flash failed: {err}. The chip was left in a defined state; rerun the command to retry.")
        })
}

/// Read the ESP-IDF image header (magic 0xE9, chip ID at byte offset 12)
/// and refuse to flash an image built for a different chip family — the
/// classic cause of a silently bricked-looking board after a mistargeted
/// build. Raw/non-IDF binaries (no magic) are left alone.
pub(crate) fn check_image_chip(data: &[u8], connected: Chip) -> Result<()> {
    const ESP_MAGIC: u8 = 0xE9;
    if data.len() < 24 || data[0] != ESP_MAGIC {
        return Ok(());
    }
    let image_chip_id = u16::from_le_bytes([data[12], data[13]]);
    let image_chip = Chip::try_from(image_chip_id)
        .map_err(|_| anyhow::anyhow!("image header claims unknown chip ID {image_chip_id}"))?;
    if image_chip != connected {
        anyhow::bail!(
            "chip mismatch: this image was built for {image_chip:?}, but the \
             connected chip is {connected:?}. Flashing it would leave the board \
             unbootable. Rebuild for the right target (idf.py set-target {}) \
             or connect the correct board",
            connected.to_string().to_lowercase(),
        );
    }
    Ok(())
}
