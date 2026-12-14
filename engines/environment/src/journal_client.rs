#[cfg(test)]
mod tests;

use crate::{EnvironmentClient, FileReader};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

pub struct JournalEnvironmentClient<'a> {
    reader: &'a dyn FileReader,
    folder: PathBuf,
    read: RefCell<HashMap<String, u64>>,
}

impl<'a> JournalEnvironmentClient<'a> {
    pub fn new(reader: &'a dyn FileReader, folder: PathBuf) -> Self {
        Self {
            reader,
            folder,
            read: RefCell::new(HashMap::new()),
        }
    }
}

impl EnvironmentClient for JournalEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, String> {
        let mut read = self.read.borrow_mut();
        let mut lines = String::new();
        for name in self.reader.entries(&self.folder)? {
            let offset = read.get(&name).copied().unwrap_or(0);
            let added = self.reader.read_from(&self.folder.join(&name), offset)?;
            let whole = added
                .iter()
                .rposition(|byte| *byte == b'\n')
                .map_or(0, |end| end + 1);
            lines.push_str(&String::from_utf8_lossy(&added[..whole]));
            read.insert(name, offset + whole as u64);
        }
        Ok(lines)
    }
}
