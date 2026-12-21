use crate::SourceFailure;

pub trait CommandRunner {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure>;
}
