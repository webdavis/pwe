use crate::{Service, Warning, refresh_warning, service_warning};
use std::time::{Duration, SystemTime};

const LIMIT: Duration = Duration::from_secs(5 * 60);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(100_000)
}

#[test]
fn a_service_that_never_ran_is_warned_of() {
    assert_eq!(
        service_warning(Service::NeverRan),
        Some(Warning::ServiceNeverRan)
    );
}

#[test]
fn a_stopped_service_is_warned_of_as_not_running() {
    assert_eq!(
        service_warning(Service::Stopped),
        Some(Warning::ServiceNotRunning)
    );
}

#[test]
fn a_running_service_is_not_warned_of() {
    assert_eq!(service_warning(Service::Running), None);
}

#[test]
fn pull_requests_a_running_service_never_refreshed_are_warned_of() {
    assert_eq!(
        refresh_warning(Service::Running, None, now(), LIMIT),
        Some(Warning::PullRequestsNeverRefreshed)
    );
}
