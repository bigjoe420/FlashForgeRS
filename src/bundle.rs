use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result};

use crate::{chip, detect, flash};

struct Image {
    addr: u32,
    name: String,
    data: Vec<u8>,
}

/// Flash a zip firmware bundle in one command. The zip carries its own
/// offset map, so the user never types an address:
///
/// - `manifest.json` (esptool web-installer format):
///   `[{"file": "app.bin", "address": "0x10000"}, ...]`
/// - or `flash_args` (ESP-IDF build output): one `--flash_*` flag line,
///   then alternating `offset file` lines.
///
/// Images are written in offset order with the same chip guard as the
/// single-image path; content that already matches is skipped per image.
pub fn run(path: &Path) -> Result<()> {
    let file = File::open(path)
        .with_context(|| format!("cannot open firmware bundle {}", path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .with_context(|| format!("{} is not a readable zip archive", path.display()))?;

    let mut manifest_name = None;
    for name in archive.file_names() {
        let base = name.rsplit('/').next().unwrap_or(name);
        if base == "manifest.json" || base == "flash_args" {
            manifest_name = Some(name.to_string());
            break;
        }
    }
    let manifest_name = manifest_name.ok_or_else(|| {
        anyhow::anyhow!(
            "{} has no manifest.json or flash_args at its root, so the \
flash offsets are unknown. Use a bundle produced by the project's \
firmware build (or the browser installer's firmware folder)",
            path.display()
        )
    })?;

    let manifest = {
        let mut entry = archive
            .by_name(&manifest_name)
            .context("bundle manifest could not be read")?;
        let mut text = String::new();
        std::io::Read::read_to_string(&mut entry, &mut text)?;
        text
    };
    let entries = parse_manifest(&manifest)?;

    let base_prefix = manifest_name
        .rsplit_once('/')
        .map(|(dir, _)| format!("{dir}/"))
        .unwrap_or_default();

    let mut images = Vec::new();
    for (addr, name) in entries {
        let zip_name = format!("{base_prefix}{name}");
        if archive.by_name(&zip_name).is_err() {
            let listed = archive
                .file_names()
                .map(str::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            anyhow::bail!(
                "bundle manifest lists {name}, but that file is not in the archive (contains: {listed})"
            );
        }
        let mut entry = archive
            .by_name(&zip_name)
            .with_context(|| format!("bundle image {name} could not be read"))?;
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut data)?;
        if data.is_empty() {
            anyhow::bail!("{name} in the bundle is empty, refusing to flash it");
        }
        images.push(Image { addr, name, data });
    }
    images.sort_by_key(|img| img.addr);

    println!(
        "bundle: {} ({} image(s), offsets from its manifest)",
        path.display(),
        images.len()
    );
    for img in &images {
        println!("  {:<24} 0x{:08X}  {} bytes", img.name, img.addr, img.data.len());
    }

    let port = detect::first_esp_port()?;
    println!("target: {} ({})", port.name, port.detail);
    println!("connecting at 115200, then 921600 for the transfer...");

    let mut flasher = chip::connect(&port)?;
    let mut result: Result<()> = Ok(());
    for (i, img) in images.iter().enumerate() {
        result = flash::write_image(&mut flasher, img.addr, &img.data, &img.name);
        if result.is_err() {
            eprintln!(
                "stopped after {i}/{} image(s); rerun the same command to continue, already-matching content is skipped",
                images.len()
            );
            break;
        }
    }
    drop(flasher);
    chip::release_lines(&port.name);

    if result.is_ok() {
        println!("bundle flashed; the board resets and runs the new firmware");
    }
    result
}

/// Returns (offset, file name) pairs. Accepts hex (0x...) or decimal
/// offsets in either format.
fn parse_manifest(text: &str) -> Result<Vec<(u32, String)>> {
    if text.trim_start().starts_with('[') {
        parse_manifest_json(text)
    } else {
        parse_flash_args(text)
    }
}

fn parse_manifest_json(text: &str) -> Result<Vec<(u32, String)>> {
    let value: serde_json::Value =
        serde_json::from_str(text).context("manifest.json is not valid JSON")?;
    let items = value
        .as_array()
        .context("manifest.json must be a JSON array of {file, address}")?;
    let mut out = Vec::new();
    for item in items {
        let file = item["file"]
            .as_str()
            .context("manifest entry is missing \"file\"")?;
        let addr = item["address"]
            .as_str()
            .context("manifest entry is missing \"address\"")?;
        out.push((parse_offset(addr)?, file.to_string()));
    }
    Ok(out)
}

fn parse_flash_args(text: &str) -> Result<Vec<(u32, String)>> {
    let mut tokens: Vec<&str> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // The optional leading line of --flash_mode/--flash_size flags
        // is handled by dropping every --flag and its value.
        tokens.extend(line.split_whitespace());
    }
    let mut args: Vec<&str> = Vec::new();
    let mut skip_flag_value = false;
    for tok in tokens {
        if skip_flag_value {
            skip_flag_value = false;
            continue;
        }
        if let Some(flag) = tok.strip_prefix("--") {
            if flag.starts_with("flash_") {
                skip_flag_value = true;
                continue;
            }
        }
        args.push(tok);
    }
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        anyhow::bail!(
            "flash_args does not look like alternating \"offset file\" pairs; got {} token(s) after removing flags",
            args.len()
        );
    }
    let mut out = Vec::new();
    let mut pairs = args.iter();
    while let (Some(addr), Some(file)) = (pairs.next(), pairs.next()) {
        out.push((parse_offset(addr)?, file.to_string()));
    }
    Ok(out)
}

fn parse_offset(s: &str) -> Result<u32> {
    let (digits, radix) = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .map(|d| (d, 16))
        .unwrap_or((s, 10));
    u32::from_str_radix(digits, radix)
        .with_context(|| format!("\"{s}\" is not a valid flash offset"))
}
