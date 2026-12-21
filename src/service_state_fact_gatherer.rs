#[cfg(test)]
mod tests;

use environment::{
    CommandRunner, EnvironmentFact, EnvironmentMemory, ExternalEnvironmentInspector, FactIdentity,
    FactValue, FailureKind, InspectionFailure, Subject,
};
use environment_fact_mappers::service_process_fact_mapper::ServiceProcessEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::error::Error;
use std::time::SystemTime;

pub struct ServiceStateFactGatherer<'a> {
    pub saved: &'a dyn EnvironmentMemory,
    pub runner: &'a dyn CommandRunner,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl FactGatherer for ServiceStateFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let process = FactIdentity {
            subject: Subject::Machine,
            key: "service.process".to_string(),
        };
        let saved = match self.saved.recall(&process) {
            Ok(saved) => saved,
            Err(failure) => return (vec![], vec![Box::new(failure)]),
        };
        let Some(saved) = saved else {
            return (
                vec![EnvironmentFact {
                    identity: FactIdentity {
                        subject: Subject::Machine,
                        key: "service.state".to_string(),
                    },
                    value: FactValue::Text("never_started".to_string()),
                    observed: (self.current_time)(),
                    since: None,
                }],
                vec![],
            );
        };
        let Some((pid, started)) = pid_and_start(saved) else {
            let failure = InspectionFailure {
                identity: Some(process),
                kind: FailureKind::Unreadable,
                message: "unreadable value".to_string(),
            };
            return (vec![], vec![Box::new(failure)]);
        };
        let (client, mapper) =
            ServiceProcessEnvironmentFactMapper::with_client(self.runner, pid, started);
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

fn pid_and_start(fact: EnvironmentFact) -> Option<(u64, String)> {
    let FactValue::Pieces(mut pieces) = fact.value else {
        return None;
    };
    match (pieces.remove("pid"), pieces.remove("started")) {
        (Some(FactValue::Number(pid)), Some(FactValue::Text(started))) => {
            Some((pid as u64, started))
        }
        _ => None,
    }
}
