#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, ExternalEnvironmentInspector, FileReader, SessionJournalEnvironmentClient,
    Subject,
};
use environment_fact_mappers::harness_event_fact_mapper::HarnessEventEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::error::Error;
use std::path::PathBuf;
use std::time::SystemTime;

pub struct SessionJournalFactGatherer<'a> {
    client: SessionJournalEnvironmentClient<'a>,
    mapper: HarnessEventEnvironmentFactMapper,
    file: PathBuf,
    session: Option<Subject>,
    current_time: &'a dyn Fn() -> SystemTime,
}

impl<'a> SessionJournalFactGatherer<'a> {
    pub fn new(
        reader: &'a dyn FileReader,
        file: PathBuf,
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
            current_time,
        }
    }
}

impl FactGatherer for SessionJournalFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        if self.session.is_none() {
            let failure = format!("{}: not named for a session", self.file.display());
            return (vec![], vec![failure.into()]);
        }
        let inspector = ExternalEnvironmentInspector {
            client: &self.client,
            mapper: &self.mapper,
            current_time: self.current_time,
        };
        EnvironmentInspectorFactGathererAdapter {
            inspector: &inspector,
        }
        .gather()
    }
}
