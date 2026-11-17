use septerra_core::assets::Install;
use septerra_core::filesystem::FileSystem;
use std::{env, process};

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 3 || args[0] != "inspect" || args[1] != "--root" {
        return Err("usage: cargo run -p tools -- inspect --root <path>".into());
    }
    let install = Install::open(&args[2]).map_err(|e| e.to_string())?;
    let (first, last) = install
        .first_last_keys()
        .ok_or("index contains no records")?;
    println!("manifest entries: {}", install.manifest.entries.len());
    println!("index records: {}", install.index.len());
    let text_bytes = std::fs::metadata(
        FileSystem::new(&install.root)
            .resolve("text.db")
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?
    .len();
    println!("text.db bytes: {text_bytes}");
    println!("first key: {first:#010x}");
    println!("last key: {last:#010x}");
    let rec = install
        .index
        .iter()
        .find(|r| r.key == 0x05000001)
        .ok_or("TX00 key 0x05000001 is missing")?;
    let data = install.record_data(rec).map_err(|e| e.to_string())?;
    if data.get(..4) != Some(b"TX00") {
        return Err(format!(
            "key 0x05000001 has unexpected payload tag {:?}",
            data.get(..4)
        ));
    }
    println!(
        "TX00 key 0x05000001: {} bytes, selector {}, stored {} bytes",
        data.len(),
        rec.compression,
        rec.stored_len
    );
    let compressed = install
        .validate_compressed_records()
        .map_err(|e| e.to_string())?;
    if compressed != 807 {
        return Err(format!(
            "expected 807 selector-1 records, found {compressed}"
        ));
    }
    println!("LZO1X records decoded: {compressed}");
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("inspect failed: {e}");
        process::exit(1)
    }
}
