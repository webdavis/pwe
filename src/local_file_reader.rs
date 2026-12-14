#[cfg(test)]
mod tests;

use environment::FileReader;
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

    fn read_from(&self, _file: &Path, _offset: u64) -> Result<Vec<u8>, String> {
        Ok(vec![])
    }
}
