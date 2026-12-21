use crate::{service, service_fact};
use background_service::Service;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::SystemTime;

fn service_state(state: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: "service.state".to_string(),
        },
        value: FactValue::Text(state.to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

#[test]
fn the_background_services_state_is_read_from_its_service_state_fact() {
    for (word, state) in [
        ("never_started", Some(Service::NeverRan)),
        ("stopped", Some(Service::Stopped)),
        ("running", Some(Service::Running)),
        ("paused", None),
    ] {
        assert_eq!(service(&[service_state(word)]), state, "{word}");
    }
    assert_eq!(service(&[]), None);
}

#[test]
fn the_background_services_state_is_written_as_its_service_state_fact() {
    for (state, word) in [
        (Service::NeverRan, "never_started"),
        (Service::Stopped, "stopped"),
        (Service::Running, "running"),
    ] {
        assert_eq!(
            service_fact(state, SystemTime::UNIX_EPOCH),
            service_state(word)
        );
    }
}

#[test]
fn a_service_state_that_is_not_text_is_no_state() {
    let said = EnvironmentFact {
        value: FactValue::Number(1.0),
        ..service_state("")
    };

    assert_eq!(service(&[said]), None);
}
