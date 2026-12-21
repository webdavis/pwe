#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentInspector, ExternalEnvironmentInspector, FactIdentity, FactValue,
    FileReader, SessionJournalEnvironmentClient, Subject,
};
use environment_fact_mappers::harness_event_fact_mapper::HarnessEventEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::collections::BTreeMap;
use std::error::Error;
use std::path::PathBuf;
use std::time::SystemTime;

pub struct SessionJournalFactGatherer<'a> {
    client: SessionJournalEnvironmentClient<'a>,
    mapper: HarnessEventEnvironmentFactMapper,
    file: PathBuf,
    session: Option<Subject>,
    saved: &'a dyn EnvironmentInspector,
    current_time: &'a dyn Fn() -> SystemTime,
}

impl<'a> SessionJournalFactGatherer<'a> {
    pub fn new(
        reader: &'a dyn FileReader,
        file: PathBuf,
        saved: &'a dyn EnvironmentInspector,
        current_time: &'a dyn Fn() -> SystemTime,
    ) -> Self {
        let name = file
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self {
            client: SessionJournalEnvironmentClient::new(reader, file.clone()),
            mapper: HarnessEventEnvironmentFactMapper::of_journal(&name),
            session: HarnessEventEnvironmentFactMapper::session_of(&name),
            file,
            saved,
            current_time,
        }
    }
}

impl FactGatherer for SessionJournalFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let Some(session) = &self.session else {
            let failure = format!("{}: not named for a session", self.file.display());
            return (vec![], vec![failure.into()]);
        };
        let saved = self.saved.inspect();
        if !saved.failures.is_empty() {
            let failures = saved.failures.into_iter();
            return (
                vec![],
                failures
                    .map(|failure| Box::new(failure) as Box<dyn Error>)
                    .collect(),
            );
        }
        let position = saved
            .facts
            .iter()
            .find(|fact| {
                fact.identity.subject == *session && fact.identity.key == "journal.read_position"
            })
            .map(|fact| &fact.value);
        let piece = |name: &str| match position {
            Some(FactValue::Pieces(pieces)) => match pieces.get(name) {
                Some(FactValue::Number(number)) => Some(*number as u64),
                _ => None,
            },
            _ => None,
        };
        self.client.resume_at(piece("bytes").unwrap_or(0));
        self.mapper.continue_after(piece("report"));
        let inspector = ExternalEnvironmentInspector {
            client: &self.client,
            mapper: &self.mapper,
            current_time: self.current_time,
        };
        let (mut facts, failures) = EnvironmentInspectorFactGathererAdapter {
            inspector: &inspector,
        }
        .gather();
        if failures.is_empty() {
            let mut position = BTreeMap::from([(
                "bytes".to_string(),
                FactValue::Number(self.client.position() as f64),
            )]);
            if let Some(report) = self.mapper.last_report() {
                position.insert("report".to_string(), FactValue::Number(report as f64));
            }
            facts.push(EnvironmentFact {
                identity: FactIdentity {
                    subject: session.clone(),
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
