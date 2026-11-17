use septerra_core::assets::Install;
use septerra_core::filesystem::FileSystem;
use std::{env, process};

const TEXT_SELECTOR: u32 = 3;
const M2_SELECTOR: u32 = 6;
const MAX_SUMMARY_RECORD_BYTES: u32 = 32 * 1024 * 1024;
const TEXT_SUMMARY_COUNT: usize = 3;

fn print_record_summary(
    install: &Install,
    record: &septerra_core::assets::IndexRecord,
) -> Result<(), String> {
    if record.logical_len > MAX_SUMMARY_RECORD_BYTES {
        return Err(format!(
            "record {:#010x} logical length {} exceeds summary limit {}",
            record.key, record.logical_len, MAX_SUMMARY_RECORD_BYTES
        ));
    }
    let data = install.record_data(record).map_err(|e| e.to_string())?;
    let tag = match data.get(..4) {
        Some(bytes) if bytes.iter().all(u8::is_ascii_graphic) => {
            String::from_utf8_lossy(bytes).into_owned()
        }
        Some(_) => "non-printable".to_owned(),
        None => "shorter-than-4-bytes".to_owned(),
    };
    println!(
        "record {:#010x}: selector {}, compression {}, stored {} bytes, decoded {} bytes, tag {}",
        record.key,
        record.file_selector,
        record.compression,
        record.stored_len,
        data.len(),
        tag
    );
    Ok(())
}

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

    println!("additional text.db record summaries (selector {TEXT_SELECTOR}):");
    for record in install
        .index
        .iter()
        .filter(|record| record.file_selector == TEXT_SELECTOR && record.key != 0x05000001)
        .take(TEXT_SUMMARY_COUNT)
    {
        print_record_summary(&install, record)?;
    }
    let m2_record = install
        .index
        .iter()
        .find(|record| record.file_selector == M2_SELECTOR)
        .ok_or("indexed M2.DB entry (selector 6) is missing")?;
    println!("indexed M2.DB entry summary (selector {M2_SELECTOR}):");
    print_record_summary(&install, m2_record)?;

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
