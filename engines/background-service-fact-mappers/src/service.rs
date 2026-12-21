#[cfg(test)]
mod tests;

use background_service::Service;
use environment::{EnvironmentFact, FactValue, Subject};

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
