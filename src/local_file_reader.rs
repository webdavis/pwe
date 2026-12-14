#[cfg(test)]
mod tests;

use environment::FileReader;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub struct LocalFileReader;

impl FileReader for LocalFileReader {
    fn entries(&self, folder: &Path) -> Result<Vec<String>, String> {
        let complaint = |error: std::io::Error| format!("{}: {error}", folder.display());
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

    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, String> {
        let mut opened = File::open(file).map_err(|error| error.to_string())?;
        opened
            .seek(SeekFrom::Start(offset))
            .map_err(|error| error.to_string())?;
        let mut read = vec![];
        opened
            .read_to_end(&mut read)
            .map_err(|error| error.to_string())?;
        Ok(read)
    }
}
