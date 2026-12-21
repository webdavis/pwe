#[cfg(test)]
mod tests;

use background_service::{Warning, service_warning};
use background_service_fact_mappers::service;
use environment::EnvironmentFact;
use fact_gatherers::FactGatherer;
use std::error::Error;

pub struct FactGathererServiceWarningDecorator<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub words: &'a dyn Fn(Warning) -> String,
}

impl FactGatherer for FactGathererServiceWarningDecorator<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, mut failures) = self.gatherer.gather();
        let warning = service(&facts).and_then(service_warning);
        failures.extend(warning.map(|warning| (self.words)(warning).into()));
        (facts, failures)
    }
}
