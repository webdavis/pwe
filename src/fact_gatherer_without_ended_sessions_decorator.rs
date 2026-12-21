use agent_fact_mappers::without_ended_sessions;
use environment::EnvironmentFact;
use fact_gatherers::FactGatherer;
use std::error::Error;

pub struct FactGathererWithoutEndedSessionsDecorator<'a> {
    pub gatherer: &'a dyn FactGatherer,
}

impl FactGatherer for FactGathererWithoutEndedSessionsDecorator<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, failures) = self.gatherer.gather();
        (without_ended_sessions(facts), failures)
    }
}
