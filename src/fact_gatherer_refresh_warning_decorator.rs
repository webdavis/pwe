#[cfg(test)]
mod tests;

use background_service::{Warning, refresh_warning};
use background_service_fact_mappers::{refreshed, service};
use environment::{EnvironmentFact, FactCachePolicy};
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::SystemTime;

pub struct FactGathererRefreshWarningDecorator<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub current_time: &'a dyn Fn() -> SystemTime,
    pub words: &'a dyn Fn(Warning) -> String,
}

impl FactGatherer for FactGathererRefreshWarningDecorator<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, mut failures) = self.gatherer.gather();
        let warning = service(&facts).and_then(|service| {
            refresh_warning(
                service,
                refreshed(&facts),
                (self.current_time)(),
                FactCachePolicy::PULL_REQUEST_MAX_AGE,
            )
        });
        failures.extend(warning.map(|warning| (self.words)(warning).into()));
        (facts, failures)
    }
}
