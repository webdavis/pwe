use crate::SourceFailure;
use std::path::Path;

pub trait FileReader {
    fn entries(&self, folder: &Path) -> Result<Vec<String>, SourceFailure>;
    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, SourceFailure>;
}
