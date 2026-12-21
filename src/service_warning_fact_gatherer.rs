#[cfg(test)]
mod tests;

use background_service::{Warning, refresh_warning, service_warning};
use background_service_fact_mappers::{refreshed, service};
use environment::{EnvironmentFact, FactCachePolicy};
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::SystemTime;

pub struct ServiceWarningFactGatherer<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub current_time: &'a dyn Fn() -> SystemTime,
    pub warns_about_refresh: bool,
    pub words: &'a dyn Fn(Warning) -> String,
}

impl FactGatherer for ServiceWarningFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, mut failures) = self.gatherer.gather();
        let Some(service) = service(&facts) else {
            return (facts, failures);
        };
        let warning = service_warning(service).or_else(|| {
            self.warns_about_refresh
                .then(|| {
                    refresh_warning(
                        service,
                        refreshed(&facts),
                        (self.current_time)(),
                        FactCachePolicy::PULL_REQUEST_MAX_AGE,
                    )
                })
                .flatten()
        });
        failures.extend(warning.map(|warning| (self.words)(warning).into()));
        (facts, failures)
    }
}
