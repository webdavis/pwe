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

    pub fn resume_at(&self, position: u64) {
        self.read.set(position);
    }

    pub fn position(&self) -> u64 {
        self.read.get()
    }
}

impl EnvironmentClient for SessionJournalEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        let added = self
            .reader
            .read_from(&self.file, self.read.get())
            .map_err(|failure| SourceFailure {
                message: format!("{}: {}", self.file.display(), failure.message),
                ..failure
            })?;
        let whole = added
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |end| end + 1);
        self.read.set(self.read.get() + whole as u64);
        Ok(String::from_utf8_lossy(&added[..whole]).into_owned())
    }
}
