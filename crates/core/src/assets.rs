use crate::filesystem::FileSystem;
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum AssetError {
    Io(std::io::Error),
    Manifest(String),
    Index(String),
    Decode(String),
}
impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Manifest(e) | Self::Index(e) | Self::Decode(e) => f.write_str(e),
        }
    }
}
impl std::error::Error for AssetError {}
impl From<std::io::Error> for AssetError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestKind {
    Local,
    Optional,
    Ordinary { selector: u8 },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    pub source_line: String,
    pub path: PathBuf,
    pub kind: ManifestKind,
}
#[derive(Debug, Clone)]
pub struct Manifest {
    pub header: String,
    pub entries: Vec<ManifestEntry>,
    pub directory: PathBuf,
}

impl Manifest {
    pub fn parse(text: &str, external_root: impl AsRef<Path>) -> Result<Self, AssetError> {
        let external_root = external_root.as_ref();
        let directory = external_root.to_path_buf();
        let mut lines = text.lines();
        let header = lines
            .next()
            .ok_or_else(|| AssetError::Manifest("manifest is empty".into()))?
            .trim_end_matches('\r')
            .to_owned();
        let mut entries = Vec::new();
        for (line_no, raw) in lines.enumerate() {
            let line = raw.trim_end_matches('\r').trim();
            if line.is_empty() {
                continue;
            }
            let (kind, suffix) = if line
                .get(..7)
                .is_some_and(|s| s.eq_ignore_ascii_case("[LOCAL]"))
            {
                (ManifestKind::Local, &line[7..])
            } else if line
                .get(..8)
                .is_some_and(|s| s.eq_ignore_ascii_case("[OPTION]"))
            {
                (ManifestKind::Optional, &line[8..])
            } else {
                if line.len() < 4 || !line.is_char_boundary(3) {
                    return Err(AssetError::Manifest(format!(
                        "line {} has no ordinary selector and path",
                        line_no + 2
                    )));
                }
                let bytes = line.as_bytes();
                if !bytes[3].is_ascii_digit() {
                    return Err(AssetError::Manifest(format!(
                        "line {} has invalid ordinary selector",
                        line_no + 2
                    )));
                }
                let selector = bytes[3] - b'0';
                if selector > 1 {
                    return Err(AssetError::Manifest(format!(
                        "line {} has unsupported ordinary selector {selector}",
                        line_no + 2
                    )));
                }
                (
                    ManifestKind::Ordinary {
                        selector,
                    },
                    &line[4..],
                )
            };
            let suffix = suffix.trim_start_matches(['\\', '/']);
            if suffix.is_empty() {
                return Err(AssetError::Manifest(format!(
                    "line {} has an empty path",
                    line_no + 2
                )));
            }
            let path = match kind {
                ManifestKind::Local | ManifestKind::Optional => directory.join(suffix),
                ManifestKind::Ordinary { .. } => external_root.join(suffix),
            };
            entries.push(ManifestEntry {
                source_line: line.into(),
                path,
                kind,
            });
        }
        Ok(Self {
            header,
            entries,
            directory,
        })
    }

    pub fn load(root: impl AsRef<Path>) -> Result<Self, AssetError> {
        let root = root.as_ref();
        let fs = FileSystem::new(root);
        let bytes = fs.read("septerra.mft")?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|e| AssetError::Manifest(format!("manifest is not UTF-8/ASCII: {e}")))?;
        Self::parse(text, root)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexRecord {
    pub key: u32,
    pub file_selector: u32,
    pub offset: u32,
    pub logical_len: u32,
    pub compression: u8,
    pub compression_aux: [u8; 3],
    pub stored_len: u32,
    pub opaque_a: u32,
    pub opaque_b: u32,
}
impl IndexRecord {
    pub const SIZE: usize = 32;
    pub fn parse(bytes: &[u8]) -> Result<Self, AssetError> {
        if bytes.len() != Self::SIZE {
            return Err(AssetError::Index(format!(
                "index record must be exactly 32 bytes, got {}",
                bytes.len()
            )));
        }
        let word = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        let compression = bytes[16];
        Ok(Self {
            key: word(0),
            file_selector: word(4),
            offset: word(8),
            logical_len: word(12),
            compression,
            compression_aux: [bytes[17], bytes[18], bytes[19]],
            stored_len: word(20),
            opaque_a: word(24),
            opaque_b: word(28),
        })
    }
}
pub fn parse_index(bytes: &[u8]) -> Result<Vec<IndexRecord>, AssetError> {
    if bytes.len() % IndexRecord::SIZE != 0 {
        return Err(AssetError::Index(format!(
            "index length {} is not a multiple of 32",
            bytes.len()
        )));
    }
    let records = bytes
        .chunks_exact(IndexRecord::SIZE)
        .map(IndexRecord::parse)
        .collect::<Result<Vec<_>, _>>()?;
    if records.windows(2).any(|w| w[0].key >= w[1].key) {
        return Err(AssetError::Index(
            "index keys are not strictly increasing".into(),
        ));
    }
    Ok(records)
}

#[link(name = "lzo2")]
unsafe extern "C" {
    fn lzo1x_decompress_safe(
        input: *const u8,
        input_len: usize,
        output: *mut u8,
        output_len: *mut usize,
        workmem: *mut std::ffi::c_void,
    ) -> i32;
}
pub fn decode_lzo1x(input: &[u8], expected_len: usize) -> Result<Vec<u8>, AssetError> {
    let mut output = Vec::new();
    output.try_reserve_exact(expected_len).map_err(|e| {
        AssetError::Decode(format!("cannot reserve {expected_len} output bytes: {e}"))
    })?;
    output.resize(expected_len, 0);
    let mut actual = expected_len;
    // liblzo2's safe decoder is bounded by the supplied output capacity.
    let result = unsafe {
        lzo1x_decompress_safe(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            &mut actual,
            std::ptr::null_mut(),
        )
    };
    if result != 0 {
        return Err(AssetError::Decode(format!(
            "LZO1X decode failed with code {result}"
        )));
    }
    if actual != expected_len {
        return Err(AssetError::Decode(format!(
            "LZO1X produced {actual} bytes, expected {expected_len}"
        )));
    }
    Ok(output)
}

pub struct Install {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub index: Vec<IndexRecord>,
    data_files: Vec<PathBuf>,
}
impl Install {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, AssetError> {
        let root = root.as_ref().to_path_buf();
        let manifest = Manifest::load(&root)?;
        let index_entry = manifest
            .entries
            .iter()
            .find(|e| {
                e.path
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("septerra.idx"))
            })
            .ok_or_else(|| {
                AssetError::Manifest("septerra.idx is not listed in the manifest".into())
            })?;
        let rel = index_entry
            .path
            .strip_prefix(&root)
            .map_err(|_| AssetError::Manifest("index path escaped external root".into()))?;
        let idx_bytes = FileSystem::new(&root).read(rel)?;
        let index = parse_index(&idx_bytes)?;
        let data_files = manifest
            .entries
            .iter()
            .filter(|e| {
                !e.path
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("septerra.idx"))
            })
            .map(|e| e.path.clone())
            .collect();
        Ok(Self {
            root,
            manifest,
            index,
            data_files,
        })
    }
    pub fn first_last_keys(&self) -> Option<(u32, u32)> {
        Some((self.index.first()?.key, self.index.last()?.key))
    }
    pub fn record_data(&self, record: &IndexRecord) -> Result<Vec<u8>, AssetError> {
        let file = self
            .data_files
            .get(record.file_selector as usize)
            .ok_or_else(|| {
                AssetError::Index(format!(
                    "record key {:#010x} selects missing file {}",
                    record.key, record.file_selector
                ))
            })?;
        let rel = file
            .strip_prefix(&self.root)
            .map_err(|_| AssetError::Manifest("asset path escaped external root".into()))?;
        let start = record.offset as usize;
        let len = record.stored_len as usize;
        let end = start
            .checked_add(len)
            .ok_or_else(|| AssetError::Index("record range overflows address space".into()))?;
        let stored = FileSystem::new(&self.root)
            .read_range(rel, start as u64, len)
            .map_err(|e| {
                AssetError::Index(format!(
                    "record {:#010x} range {}..{}: {e}",
                    record.key, start, end
                ))
            })?;
        match record.compression {
            0 => {
                if stored.len() != record.logical_len as usize {
                    return Err(AssetError::Index(
                        "raw record stored/logical length mismatch".into(),
                    ));
                }
                Ok(stored)
            }
            1 => decode_lzo1x(&stored, record.logical_len as usize),
            n => Err(AssetError::Decode(format!(
                "unsupported compression selector {n}"
            ))),
        }
    }
    pub fn validate_compressed_records(&self) -> Result<usize, AssetError> {
        let mut count = 0;
        for rec in &self.index {
            if rec.compression == 1 {
                self.record_data(rec)?;
                count += 1;
            }
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EV_MANIFEST: &str = "REA static observations: FUN_00446040, Evidence ev_5ce7cb215f007562ec2a43ba6836f450e40b2b3bff1431687d127f7734841b1b; ordinary paths use SourcePath, LOCAL/OPTION use manifest directory.";
    // Characterization of FUN_00446040 path branches; REA Evidence ev_5ce7cb215f007562ec2a43ba6836f450e40b2b3bff1431687d127f7734841b1b.
    #[test]
    fn manifest_branches_are_rooted_as_recorded() {
        let parsed = Manifest::parse(
            "header\nabc0ordinary.db\n[LOCAL]\\local.db\n[OPTION]\\optional.db",
            "/chosen/source",
        )
        .unwrap();
        assert!(parsed.entries[0].path.starts_with("/chosen/source"));
        assert!(parsed.entries[1].path.ends_with("local.db"));
        assert!(parsed.entries[2].path.ends_with("optional.db"));
        let _ = EV_MANIFEST;
    }
    // Characterization of the ordinary-selector caller check; REA Evidence ev_2fb3f39be3ad3e2b0c10cca314c5c6827b35a8a89ad104b689047a1c118cac46.
    #[test]
    fn manifest_rejects_ordinary_selectors_above_one() {
        assert!(Manifest::parse("header\nabc2data.db", "/synthetic/root").is_err());
        assert!(Manifest::parse("header\nabc1data.db", "/synthetic/root").is_ok());
    }
    // Characterization of 32-byte index records; REA Evidence ev_6fb75a2a6aa5c165f135eb403e538d6c7bd67ba0fb22e303e73eaccb50f770f4 and ev_45edf27bde81f78b04a5998c4742644a701a32f2d1e8806d276d6d1b64c63bb4.
    #[test]
    fn synthetic_index_record_has_typed_fields() {
        let mut b = [0u8; 32];
        b[0..4].copy_from_slice(&7u32.to_le_bytes());
        b[4..8].copy_from_slice(&2u32.to_le_bytes());
        b[12..16].copy_from_slice(&4u32.to_le_bytes());
        b[20..24].copy_from_slice(&4u32.to_le_bytes());
        let r = IndexRecord::parse(&b).unwrap();
        assert_eq!(
            (r.key, r.file_selector, r.logical_len, r.stored_len),
            (7, 2, 4, 4)
        );
    }
    #[test]
    fn index_rejects_partial_and_unsorted_data() {
        assert!(parse_index(&[0; 33]).is_err());
        let mut b = [0u8; 64];
        b[0..4].copy_from_slice(&2u32.to_le_bytes());
        b[32..36].copy_from_slice(&1u32.to_le_bytes());
        assert!(parse_index(&b).is_err());
    }
    // Characterization of the LZO1X dispatch/token path; REA Evidence ev_9def03229c21a26129dd6f02021aa037efb0860b04c42eda2aba616788aa6bb3 and ev_4205c221915bb65097b86163164317f3e00b2b00660c49c834ad1399353e5f4f.
    #[test]
    fn lzo_synthetic_literal_fixture_decodes() {
        // LZO1X initial literal run containing only this independently authored test string.
        let fixture = [20, b'a', b'b', b'c', 17, 0, 0];
        assert_eq!(decode_lzo1x(&fixture, 3).unwrap(), b"abc");
    }
    #[test]
    fn lzo_malformed_fixture_is_rejected_cleanly() {
        assert!(decode_lzo1x(&[], 0).is_err());
    }

    proptest::proptest! {
        #[test]
        fn index_parser_never_accepts_partial_records(bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
            if bytes.len() % 32 != 0 { proptest::prop_assert!(parse_index(&bytes).is_err()); }
        }
        #[test]
        fn manifest_parser_never_panics_on_synthetic_ascii(text in "[ -~]{0,512}") {
            let _ = Manifest::parse(&text, "/synthetic/root");
        }
    }
}
