#[cfg(test)]
mod tests;

use environment::{FailureKind, FileReader, SourceFailure};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub struct LocalFileReader;

impl FileReader for LocalFileReader {
    fn entries(&self, folder: &Path) -> Result<Vec<String>, SourceFailure> {
        let complaint =
            |error: std::io::Error| unavailable(format!("{}: {error}", folder.display()));
        let mut names = vec![];
        let listing = match std::fs::read_dir(folder) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
            listing => listing.map_err(complaint)?,
        };
        for entry in listing {
            let entry = entry.map_err(complaint)?;
            if entry.file_type().map_err(complaint)?.is_file() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, SourceFailure> {
        let complaint = |error: std::io::Error| unavailable(error.to_string());
        let mut opened = File::open(file).map_err(complaint)?;
        let held = opened.metadata().map_err(complaint)?.len();
        if held < offset {
            return Err(unavailable(format!(
                "holds {held} bytes, fewer than the {offset} already read"
            )));
        }
        opened.seek(SeekFrom::Start(offset)).map_err(complaint)?;
        let mut read = vec![];
        opened.read_to_end(&mut read).map_err(complaint)?;
        Ok(read)
    }
}

fn unavailable(message: String) -> SourceFailure {
    SourceFailure {
        kind: FailureKind::Unavailable,
        message,
    }
}
