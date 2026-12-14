#[cfg(test)]
mod tests;

use crate::{EnvironmentClient, FileReader};
use std::path::PathBuf;

pub struct JournalEnvironmentClient<'a> {
    reader: &'a dyn FileReader,
    folder: PathBuf,
}

impl<'a> JournalEnvironmentClient<'a> {
    pub fn new(reader: &'a dyn FileReader, folder: PathBuf) -> Self {
        Self { reader, folder }
    }
}

impl EnvironmentClient for JournalEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, String> {
        let mut lines = String::new();
        for name in self.reader.entries(&self.folder)? {
            let added = self.reader.read_from(&self.folder.join(&name), 0)?;
            lines.push_str(&String::from_utf8_lossy(&added));
        }
        Ok(lines)
    }
}
