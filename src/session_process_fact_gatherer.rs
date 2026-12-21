#[cfg(test)]
mod tests;

use environment::{
    CommandRunner, EnvironmentFact, EnvironmentInspector, ExternalEnvironmentInspector,
    FactIdentity, FactValue,
};
use environment_fact_mappers::session_process_fact_mapper::SessionProcessEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::error::Error;
use std::time::SystemTime;

pub struct SessionProcessFactGatherer<'a> {
    pub saved: &'a dyn EnvironmentInspector,
    pub runner: &'a dyn CommandRunner,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl FactGatherer for SessionProcessFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let saved = match self.saved.inspect() {
            Ok(saved) => saved,
            Err(failure) => return (vec![], vec![Box::new(failure)]),
        };
        let reported: Vec<_> = saved
            .iter()
            .filter(|fact| fact.identity.key == "session.process")
            .filter(|fact| {
                let text_of = |key: &str| {
                    saved.iter().find_map(|other| match &other.value {
                        FactValue::Text(text)
                            if other.identity.subject == fact.identity.subject
                                && other.identity.key == key =>
                        {
                            Some(text.as_str())
                        }
                        _ => None,
                    })
                };
                text_of("session.state") == Some("live")
                    && text_of("session.process_state") != Some("gone")
            })
            .filter_map(|fact| {
                let FactValue::Pieces(pieces) = &fact.value else {
                    return None;
                };
                let (Some(FactValue::Number(pid)), Some(FactValue::Text(started))) =
                    (pieces.get("pid"), pieces.get("started"))
                else {
                    return None;
                };
                let identity = FactIdentity {
                    subject: fact.identity.subject.clone(),
                    key: "session.process_state".to_string(),
                };
                Some((identity, *pid as u64, started.clone()))
            })
            .collect();
        if reported.is_empty() {
            return (vec![], vec![]);
        }
        let (client, mapper) =
            SessionProcessEnvironmentFactMapper::with_client(self.runner, reported);
        let inspector = ExternalEnvironmentInspector {
            client: &client,
            mapper: &mapper,
            current_time: self.current_time,
        };
        EnvironmentInspectorFactGathererAdapter {
            inspector: &inspector,
        }
        .gather()
    }
}
