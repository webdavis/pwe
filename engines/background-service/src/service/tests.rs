use crate::{Record, Service, UnreadableRecord, service};

#[test]
fn a_service_with_no_record_never_ran() {
    assert_eq!(service(Record::Missing), Ok(Service::NeverRan));
}

#[test]
fn a_service_whose_recorded_process_runs_is_running() {
    assert_eq!(
        service(Record::Kept { running: true }),
        Ok(Service::Running)
    );
}

#[test]
fn a_service_whose_recorded_process_is_gone_is_stopped() {
    assert_eq!(
        service(Record::Kept { running: false }),
        Ok(Service::Stopped)
    );
}

#[test]
fn a_record_that_cannot_be_understood_is_a_failure_and_no_state() {
    assert_eq!(service(Record::Unreadable), Err(UnreadableRecord));
}
