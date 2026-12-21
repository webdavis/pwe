use environment::EnvironmentFact;
use std::error::Error;

pub trait FactGatherer {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>);
}
