#[cfg(test)]
mod tests;

use crate::{EnvironmentClient, FileReader};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

pub struct JournalEnvironmentClient<'a> {
    reader: &'a dyn FileReader,
    folder: Option<PathBuf>,
    read: RefCell<HashMap<String, u64>>,
}

impl<'a> JournalEnvironmentClient<'a> {
    pub fn new(reader: &'a dyn FileReader, folder: Option<PathBuf>) -> Self {
        Self {
            reader,
            folder,
            read: RefCell::new(HashMap::new()),
        }
    }
}

impl EnvironmentClient for JournalEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, String> {
        let folder = self
            .folder
            .as_deref()
            .ok_or("journals: no folder to read them from")?;
        let mut read = self.read.borrow().clone();
        let mut lines = String::new();
        for name in self
            .reader
            .entries(folder)
            .map_err(|failure| failure.message)?
        {
            let file = folder.join(&name);
            let offset = read.get(&name).copied().unwrap_or(0);
            let added = self
                .reader
                .read_from(&file, offset)
                .map_err(|failure| format!("{}: {}", file.display(), failure.message))?;
            let whole = added
                .iter()
                .rposition(|byte| *byte == b'\n')
                .map_or(0, |end| end + 1);
            lines.push_str(&String::from_utf8_lossy(&added[..whole]));
            read.insert(name, offset + whole as u64);
        }
        self.read.replace(read);
        Ok(lines)
    }
}
