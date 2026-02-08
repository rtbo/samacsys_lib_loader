use std::{path::Path, sync::Arc};

use async_zip::base::read::seek::ZipFileReader;
use futures_lite::AsyncReadExt;
use tokio::{fs, io, sync::Mutex};
use tokio_util::compat::TokioAsyncReadCompatExt;

#[derive(Debug)]
pub enum SamacError {
    ZipError(async_zip::error::ZipError),
    IoError(std::io::Error),
    NotSamacFile,
}

impl From<async_zip::error::ZipError> for SamacError {
    fn from(e: async_zip::error::ZipError) -> Self {
        SamacError::ZipError(e)
    }
}

impl From<std::io::Error> for SamacError {
    fn from(e: std::io::Error) -> Self {
        SamacError::IoError(e)
    }
}

impl std::fmt::Display for SamacError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SamacError::ZipError(e) => write!(f, "Zip error: {:?}", e),
            SamacError::IoError(e) => write!(f, "IO error: {:?}", e),
            SamacError::NotSamacFile => write!(f, "File is not a valid SamacSys component"),
        }
    }
}

impl std::error::Error for SamacError {}

pub enum EntryKind {
    Stp3d,
    Wrl3d,
    KicadSym,
    KicadMod,
}

pub struct Entry {
    kind: EntryKind,
    index: usize,
    name: String,
}

impl Entry {
    pub fn kind(&self) -> &EntryKind {
        &self.kind
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

pub struct Archive {
    inner: Arc<Mutex<ZipFileReader<tokio_util::compat::Compat<io::BufReader<fs::File>>>>>,
    entries: Vec<Entry>,
}

impl Archive {
    pub async fn read_from_file<P: AsRef<Path>>(path: P) -> Result<Archive, SamacError> {
        if path.as_ref().extension().and_then(|s| s.to_str()) != Some("zip") {
            return Err(SamacError::NotSamacFile);
        }
        let file = fs::File::open(path).await?;
        let archive = io::BufReader::new(file);
        let reader = ZipFileReader::with_tokio(archive).await?;
        let mut entries = Vec::new();

        for i in 0..reader.file().entries().len() {
            let entry = reader.file().entries().get(i).unwrap();
            let Ok(name) = entry.filename().as_str() else {
                continue;
            };
            if entry.dir().unwrap_or(true) {
                continue;
            }
            if name.ends_with(".stp") || name.ends_with(".step") {
                entries.push(Entry {
                    kind: EntryKind::Stp3d,
                    index: i,
                    name: name.to_string(),
                });
            } else if name.ends_with(".wrl") {
                entries.push(Entry {
                    kind: EntryKind::Wrl3d,
                    index: i,
                    name: name.to_string(),
                });
            } else if name.ends_with(".kicad_sym") {
                entries.push(Entry {
                    kind: EntryKind::KicadSym,
                    index: i,
                    name: name.to_string(),
                });
            } else if name.ends_with(".kicad_mod") {
                entries.push(Entry {
                    kind: EntryKind::KicadMod,
                    index: i,
                    name: name.to_string(),
                });
            }
        }
        if entries.is_empty() {
            return Err(SamacError::NotSamacFile);
        }
        Ok(Archive {
            inner: Arc::new(Mutex::new(reader)),
            entries,
        })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub async fn extract_to_path<P: AsRef<Path>>(
        &self,
        entry: &Entry,
        path: P,
    ) -> anyhow::Result<()> {
        let mut inner = self.inner.lock().await;
        let mut entry_reader = inner.reader_without_entry(entry.index).await?;
        let parent = path.as_ref().parent().unwrap();
        if !parent.exists() {
            fs::create_dir_all(parent).await?;
        }
        let output_file = fs::File::create(path).await?;
        futures_lite::io::copy(&mut entry_reader, &mut output_file.compat()).await?;
        Ok(())
    }

    pub async fn extract_to_string(&self, entry: &Entry) -> anyhow::Result<String> {
        let mut inner = self.inner.lock().await;
        let mut entry_reader = inner.reader_without_entry(entry.index).await?;
        let mut output = String::new();
        entry_reader.read_to_string(&mut output).await?;
        Ok(output)
    }
}
