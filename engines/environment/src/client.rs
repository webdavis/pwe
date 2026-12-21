use crate::SourceFailure;
use std::rc::Rc;

pub trait EnvironmentClient {
    fn fetch(&self) -> Result<String, SourceFailure>;
}

impl<C: EnvironmentClient + ?Sized> EnvironmentClient for &C {
    fn fetch(&self) -> Result<String, SourceFailure> {
        (**self).fetch()
    }
}

impl<C: EnvironmentClient + ?Sized> EnvironmentClient for Rc<C> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        (**self).fetch()
    }
}
