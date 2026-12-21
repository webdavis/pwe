#[cfg(test)]
mod tests;

use background_service::Service;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::SystemTime;

const STATE: &str = "service.state";

pub fn service(facts: &[EnvironmentFact]) -> Option<Service> {
    let fact = facts
        .iter()
        .find(|fact| fact.identity.subject == Subject::Machine && fact.identity.key == STATE)?;
    match &fact.value {
        FactValue::Text(word) => match word.as_str() {
            "never_started" => Some(Service::NeverRan),
            "stopped" => Some(Service::Stopped),
            "running" => Some(Service::Running),
            _ => None,
        },
        _ => None,
    }
}

pub fn service_fact(service: Service, observed: SystemTime) -> EnvironmentFact {
    let word = match service {
        Service::NeverRan => "never_started",
        Service::Stopped => "stopped",
        Service::Running => "running",
    };
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: STATE.to_string(),
        },
        value: FactValue::Text(word.to_string()),
        observed,
        since: None,
    }
}
