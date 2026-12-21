#[cfg(test)]
mod tests;

use crate::{EnvironmentClient, FileReader, SourceFailure};
use std::cell::Cell;
use std::path::PathBuf;

pub struct SessionJournalEnvironmentClient<'a> {
    reader: &'a dyn FileReader,
    file: PathBuf,
    read: Cell<u64>,
}

impl<'a> SessionJournalEnvironmentClient<'a> {
    pub fn new(reader: &'a dyn FileReader, file: PathBuf) -> Self {
        Self {
            reader,
            file,
            read: Cell::new(0),
        }
    }
}

impl EnvironmentClient for SessionJournalEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        let added = self.reader.read_from(&self.file, self.read.get())?;
        self.read.set(self.read.get() + added.len() as u64);
        Ok(String::from_utf8_lossy(&added).into_owned())
    }
}
