use environment::EnvironmentFact;
use std::error::Error;

pub trait FactGatherer {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>);
}

impl<G: FactGatherer + ?Sized> FactGatherer for &G {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (**self).gather()
    }
}
