use super::SessionProcessEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject,
};
use std::time::{Duration, SystemTime};

const LISTING: &str = "  361 Thu Apr  1 07:48:40 1976    \n 4242 Fri Dec 18 07:30:51 2026    \n";

fn session(id: &str) -> Subject {
    Subject::Session {
        harness: "omp".to_string(),
        session: id.to_string(),
    }
}

fn process_state_of(id: &str) -> FactIdentity {
    FactIdentity {
        subject: session(id),
        key: "session.process_state".to_string(),
    }
}

fn process_state(id: &str, state: &str, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: process_state_of(id),
        value: FactValue::Text(state.to_string()),
        observed,
        since: None,
    }
}

#[test]
fn a_process_with_the_same_id_and_start_is_running() {
    let observed = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
    let mapper = SessionProcessEnvironmentFactMapper {
        reported: vec![(
            process_state_of("01a2"),
            4242,
            "Fri Dec 18 07:30:51 2026".to_string(),
        )],
    };

    assert_eq!(
        mapper.map(LISTING, observed),
        Ok(vec![process_state("01a2", "running", observed)])
    );
}

#[test]
fn a_process_with_a_different_start_or_no_such_id_is_gone() {
    let mapper = SessionProcessEnvironmentFactMapper {
        reported: vec![
            (
                process_state_of("01a2"),
                4242,
                "Thu Dec 17 09:00:00 2026".to_string(),
            ),
            (
                process_state_of("01b7"),
                5151,
                "Fri Dec 18 07:30:51 2026".to_string(),
            ),
        ],
    };

    assert_eq!(
        mapper.map(LISTING, SystemTime::UNIX_EPOCH),
        Ok(vec![
            process_state("01a2", "gone", SystemTime::UNIX_EPOCH),
            process_state("01b7", "gone", SystemTime::UNIX_EPOCH),
        ])
    );
}

#[test]
fn an_answer_with_no_readable_line_is_one_failure_and_no_facts() {
    let mapper = SessionProcessEnvironmentFactMapper {
        reported: vec![(
            process_state_of("01a2"),
            4242,
            "Fri Dec 18 07:30:51 2026".to_string(),
        )],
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
