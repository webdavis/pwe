use crate::SourceFailure;

pub trait EnvironmentClient {
    fn fetch(&self) -> Result<String, SourceFailure>;
}

impl<C: EnvironmentClient + ?Sized> EnvironmentClient for &C {
    fn fetch(&self) -> Result<String, SourceFailure> {
        (**self).fetch()
    }
}
