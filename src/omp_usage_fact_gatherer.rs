use environment::{EnvironmentClient, EnvironmentFact};
use environment_fact_mappers::omp_usage_fact_mapper::OmpUsageEnvironmentFactMapper;
use fact_gatherers::FactGatherer;
use std::error::Error;

pub struct OmpUsageFactGatherer<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub mapper: &'a OmpUsageEnvironmentFactMapper,
}

impl FactGatherer for OmpUsageFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let answer = self.client.fetch().unwrap_or_default();
        let (facts, failures) = self.mapper.map(&answer);
        (
            facts,
            failures
                .into_iter()
                .map(|failure| Box::new(failure) as Box<dyn Error>)
                .collect(),
        )
    }
}
