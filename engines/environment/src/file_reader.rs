use std::path::Path;

pub trait FileReader {
    fn entries(&self, folder: &Path) -> Result<Vec<String>, String>;
    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, String>;
}
