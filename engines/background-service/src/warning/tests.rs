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

#[test]
fn pull_requests_a_running_service_refreshed_longer_ago_than_the_limit_are_warned_of_with_the_age()
{
    let twelve_minutes = Duration::from_secs(12 * 60);

    assert_eq!(
        refresh_warning(Service::Running, Some(now() - twelve_minutes), now(), LIMIT),
        Some(Warning::PullRequestsNotRefreshed {
            age: twelve_minutes
        })
    );
}

#[test]
fn pull_requests_a_running_service_refreshed_within_the_limit_are_not_warned_of() {
    assert_eq!(
        refresh_warning(Service::Running, Some(now() - LIMIT), now(), LIMIT),
        None
    );
}

#[test]
fn pull_requests_of_a_service_that_is_not_running_are_not_warned_of() {
    for service in [Service::NeverRan, Service::Stopped] {
        assert_eq!(refresh_warning(service, None, now(), LIMIT), None);
    }
}
