#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentMemory, FactIdentity, FactValue, FailureKind, InspectionFailure,
    SessionJournalEnvironmentClient,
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
        let read_position = FactIdentity {
            subject: mapper.session(),
            key: "journal.read_position".to_string(),
        };
        let resume = match self.saved.recall(&read_position) {
            Ok(position) => position.map(|fact| resume_point(&fact.value)),
            Err(failure) => return (vec![], vec![Box::new(failure)]),
        };
        let (bytes, report) = resume.flatten().unwrap_or((0, None));
        self.client.resume_at(bytes);
        mapper.continue_after(report);
        let (mut facts, mut failures) = self.journal.gather();
        if failures.is_empty() {
            let mut position = BTreeMap::from([(
                "bytes".to_string(),
                FactValue::Number(self.client.position() as f64),
            )]);
            if let Some(report) = mapper.last_report() {
                position.insert("report".to_string(), FactValue::Number(report as f64));
            }
            facts.push(EnvironmentFact {
                identity: read_position.clone(),
                value: FactValue::Pieces(position),
                observed: (self.current_time)(),
                since: None,
            });
        }
        if resume == Some(None) {
            failures.push(Box::new(InspectionFailure {
                identity: Some(read_position),
                kind: FailureKind::Unreadable,
                message: "cannot be understood, so the journal is read from its start".to_string(),
            }));
        }
        (facts, failures)
    }
}

fn resume_point(position: &FactValue) -> Option<(u64, Option<u64>)> {
    let FactValue::Pieces(pieces) = position else {
        return None;
    };
    let Some(FactValue::Number(bytes)) = pieces.get("bytes") else {
        return None;
    };
    match pieces.get("report") {
        None => Some((*bytes as u64, None)),
        Some(FactValue::Number(report)) => Some((*bytes as u64, Some(*report as u64))),
        Some(_) => None,
    }
}
