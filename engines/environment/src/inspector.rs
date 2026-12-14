use crate::EnvironmentFact;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Inspection {
    pub facts: Vec<EnvironmentFact>,
    pub failures: Vec<String>,
}

pub trait EnvironmentInspector {
    fn inspect(&self) -> Inspection;
}
