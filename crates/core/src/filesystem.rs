use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct FileSystem {
    root: PathBuf,
}

impl FileSystem {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolve each path component exactly first, then case-insensitively.
    /// No path component is allowed to escape the caller-supplied root.
    pub fn resolve(&self, relative: impl AsRef<Path>) -> io::Result<PathBuf> {
        let relative = relative.as_ref();
        if relative.is_absolute()
            || relative.components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            })
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "asset path must stay beneath the external root",
            ));
        }
        let mut current = self.root.clone();
        for component in relative.components() {
            let name = match component {
                std::path::Component::Normal(n) => n,
                _ => continue,
            };
            let exact = current.join(name);
            if exact.exists() {
                current = exact;
                continue;
            }
            let wanted = name.to_string_lossy();
            let mut match_path = None;
            for entry in fs::read_dir(&current)? {
                let entry = entry?;
                if entry
                    .file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&wanted)
                {
                    if match_path.is_some() {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!(
                                "ambiguous case-insensitive asset path component '{wanted}' under {}",
                                current.display()
                            ),
                        ));
                    }
                    match_path = Some(entry.path());
                }
            }
            current = match_path.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("asset '{}' was not found under {}; install on a case-insensitive filesystem or correct the path", relative.display(), self.root.display())))?;
        }
        Ok(current)
    }

    pub fn read(&self, relative: impl AsRef<Path>) -> io::Result<Vec<u8>> {
        fs::read(self.resolve(relative)?)
    }

    pub fn read_range(
        &self,
        relative: impl AsRef<Path>,
        offset: u64,
        length: usize,
    ) -> io::Result<Vec<u8>> {
        let path = self.resolve(relative)?;
        let mut file = fs::File::open(&path)?;
        let file_len = file.metadata()?.len();
        let end = offset.checked_add(length as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "asset byte range overflows")
        })?;
        if end > file_len {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!(
                    "asset byte range {offset}..{end} exceeds {} bytes in {}",
                    file_len,
                    path.display()
                ),
            ));
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(length)
            .map_err(|e| io::Error::new(io::ErrorKind::OutOfMemory, e))?;
        bytes.resize(length, 0);
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut bytes)?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("septerra-fs-{}-{n}", std::process::id()));
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn lowercase_m2_db_resolves_to_uppercase_disk_name() {
        let root = temp_dir();
        fs::write(root.join("M2.DB"), b"synthetic file").unwrap();
        let resolved = FileSystem::new(&root).resolve("m2.db").unwrap();
        assert_eq!(resolved.file_name().unwrap(), "M2.DB");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn parent_components_are_rejected() {
        let root = temp_dir();
        assert_eq!(
            FileSystem::new(&root)
                .resolve("../outside")
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn range_read_enforces_file_bounds() {
        let root = temp_dir();
        fs::write(root.join("synthetic.bin"), b"abcdef").unwrap();
        let fs = FileSystem::new(&root);
        assert_eq!(fs.read_range("synthetic.bin", 2, 3).unwrap(), b"cde");
        assert_eq!(
            fs.read_range("synthetic.bin", 5, 2).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        fs::remove_dir_all(root).unwrap();
    }
}
