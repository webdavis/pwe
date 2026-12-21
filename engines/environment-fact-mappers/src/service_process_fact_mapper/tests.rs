use super::ServiceProcessEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject,
};
use std::time::{Duration, SystemTime};

const LISTING: &str = "  361 Thu Apr  1 07:48:40 1976    \n  777 Fri Dec 18 07:30:51 2026    \n";

fn service_state(state: &str, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: "service.state".to_string(),
        },
        value: FactValue::Text(state.to_string()),
        observed,
        since: None,
    }
}

#[test]
fn a_process_with_the_same_id_and_start_is_the_service_running() {
    let observed = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
    let mapper = ServiceProcessEnvironmentFactMapper {
        pid: 777,
        started: "Fri Dec 18 07:30:51 2026".to_string(),
    };

    assert_eq!(
        mapper.map(LISTING, observed),
        Ok(vec![service_state("running", observed)])
    );
}

#[test]
fn a_process_with_a_different_start_or_no_such_id_is_the_service_stopped() {
    for (pid, started) in [
        (777, "Thu Dec 17 09:00:00 2026"),
        (5151, "Fri Dec 18 07:30:51 2026"),
    ] {
        let mapper = ServiceProcessEnvironmentFactMapper {
            pid,
            started: started.to_string(),
        };

        assert_eq!(
            mapper.map(LISTING, SystemTime::UNIX_EPOCH),
            Ok(vec![service_state("stopped", SystemTime::UNIX_EPOCH)])
        );
    }
}

#[test]
fn an_answer_with_no_readable_line_is_one_failure_and_no_facts() {
    let mapper = ServiceProcessEnvironmentFactMapper {
        pid: 777,
        started: "Fri Dec 18 07:30:51 2026".to_string(),
    };

    for answer in ["", "\n", "ps: broken\n"] {
        assert_eq!(
            mapper.map(answer, SystemTime::UNIX_EPOCH),
            Err(InspectionFailure {
                identity: None,
                kind: FailureKind::Unreadable,
                message: "ps: unreadable answer".to_string(),
            })
        );
    }
}
