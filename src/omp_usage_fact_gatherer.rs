use environment::{EnvironmentClient, EnvironmentFact, InspectionFailure};
use environment_fact_mappers::omp_usage_fact_mapper::OmpUsageEnvironmentFactMapper;
use fact_gatherers::FactGatherer;
use std::error::Error;

pub struct OmpUsageFactGatherer<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub mapper: &'a OmpUsageEnvironmentFactMapper,
}

impl FactGatherer for OmpUsageFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let answer = match self.client.fetch() {
            Ok(answer) => answer,
            Err(failure) => {
                return (
                    vec![],
                    vec![Box::new(InspectionFailure {
                        identity: None,
                        kind: failure.kind,
                        message: failure.message,
                    })],
                );
            }
        };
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
