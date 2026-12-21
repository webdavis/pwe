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
    let FactValue::Text(said) = &fact.value else {
        return None;
    };
    [Service::NeverRan, Service::Stopped, Service::Running]
        .into_iter()
        .find(|service| word(*service) == said)
}

pub fn service_fact(service: Service, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: STATE.to_string(),
        },
        value: FactValue::Text(word(service).to_string()),
        observed,
        since: None,
    }
}

fn word(service: Service) -> &'static str {
    match service {
        Service::NeverRan => "never_started",
        Service::Stopped => "stopped",
        Service::Running => "running",
    }
}
