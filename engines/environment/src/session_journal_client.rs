#[cfg(test)]
mod tests;

use crate::{EnvironmentClient, FileReader, SourceFailure};
use std::path::PathBuf;

pub struct SessionJournalEnvironmentClient<'a> {
    reader: &'a dyn FileReader,
    file: PathBuf,
}

impl<'a> SessionJournalEnvironmentClient<'a> {
    pub fn new(reader: &'a dyn FileReader, file: PathBuf) -> Self {
        Self { reader, file }
    }
}

impl EnvironmentClient for SessionJournalEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        let added = self.reader.read_from(&self.file, 0)?;
        Ok(String::from_utf8_lossy(&added).into_owned())
    }
}
