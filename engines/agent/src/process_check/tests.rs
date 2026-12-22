use crate::{Process, Session, needs_process_check};
use std::time::{Duration, SystemTime};

fn session() -> Session {
    Session {
        harness: "omp".to_string(),
        session: "01a2".to_string(),
        folder: None,
        name: None,
        parent: None,
        ended: false,
        reports: vec![],
        missed: vec![],
        cut_off: None,
        heard: SystemTime::UNIX_EPOCH + Duration::from_secs(100),
        process: Process::Running,
    }
}

#[test]
fn a_session_that_has_not_ended_and_reported_its_process_needs_a_process_check() {
    assert!(needs_process_check(&session()));
}

#[test]
fn a_session_that_did_not_report_its_process_needs_no_process_check() {
    assert!(!needs_process_check(&Session {
        process: Process::Unreported,
        ..session()
    }));
}

#[test]
fn a_session_that_ended_needs_no_process_check() {
    assert!(!needs_process_check(&Session {
        ended: true,
        ..session()
    }));
}

#[test]
fn a_session_whose_process_was_found_gone_needs_no_process_check() {
    assert!(!needs_process_check(&Session {
        process: Process::Gone {
            since: SystemTime::UNIX_EPOCH + Duration::from_secs(90),
        },
        ..session()
    }));
}
