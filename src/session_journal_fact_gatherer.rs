#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentMemory, FactIdentity, FactValue, SessionJournalEnvironmentClient,
};
use environment_fact_mappers::harness_event_fact_mapper::HarnessEventEnvironmentFactMapper;
use fact_gatherers::FactGatherer;
use std::collections::BTreeMap;
use std::error::Error;
use std::rc::Rc;
use std::time::SystemTime;

pub struct SessionJournalFactGatherer<'a, G: FactGatherer> {
    journal: G,
    client: Rc<SessionJournalEnvironmentClient<'a>>,
    mapper: Rc<HarnessEventEnvironmentFactMapper>,
    saved: &'a dyn EnvironmentMemory,
    current_time: &'a dyn Fn() -> SystemTime,
}

impl<'a, G: FactGatherer> SessionJournalFactGatherer<'a, G> {
    pub fn new(
        journal: G,
        client: Rc<SessionJournalEnvironmentClient<'a>>,
        mapper: Rc<HarnessEventEnvironmentFactMapper>,
        saved: &'a dyn EnvironmentMemory,
        current_time: &'a dyn Fn() -> SystemTime,
    ) -> Self {
        Self {
            journal,
            client,
            mapper,
            saved,
            current_time,
        }
    }
}

impl<G: FactGatherer> FactGatherer for SessionJournalFactGatherer<'_, G> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let mapper = &self.mapper;
        let session = mapper.session();
        let position = match self.saved.recall(&FactIdentity {
            subject: session.clone(),
            key: "journal.read_position".to_string(),
        }) {
            Ok(position) => position.map(|fact| fact.value),
            Err(failure) => return (vec![], vec![Box::new(failure)]),
        };
        let piece = |name: &str| match &position {
            Some(FactValue::Pieces(pieces)) => match pieces.get(name) {
                Some(FactValue::Number(number)) => Some(*number as u64),
                _ => None,
            },
            _ => None,
        };
        self.client.resume_at(piece("bytes").unwrap_or(0));
        mapper.continue_after(piece("report"));
        let (mut facts, failures) = self.journal.gather();
        if failures.is_empty() {
            let mut position = BTreeMap::from([(
                "bytes".to_string(),
                FactValue::Number(self.client.position() as f64),
            )]);
            if let Some(report) = mapper.last_report() {
                position.insert("report".to_string(), FactValue::Number(report as f64));
            }
            facts.push(EnvironmentFact {
                identity: FactIdentity {
                    subject: session,
                    key: "journal.read_position".to_string(),
                },
                value: FactValue::Pieces(position),
                observed: (self.current_time)(),
                since: None,
            });
        }
        (facts, failures)
    }
}
