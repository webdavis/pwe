use crate::SourceFailure;

pub trait EnvironmentClient {
    fn fetch(&self) -> Result<String, SourceFailure>;
}
