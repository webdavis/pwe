#[cfg(test)]
mod tests;

use crate::Service;
use std::time::{Duration, SystemTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    ServiceNeverRan,
    ServiceNotRunning,
    PullRequestsNeverRefreshed,
    PullRequestsNotRefreshed { age: Duration },
}

pub fn service_warning(service: Service) -> Option<Warning> {
    match service {
        Service::NeverRan => Some(Warning::ServiceNeverRan),
        Service::Stopped => Some(Warning::ServiceNotRunning),
        _ => None,
    }
}

pub fn refresh_warning(
    service: Service,
    refreshed: Option<SystemTime>,
    now: SystemTime,
    limit: Duration,
) -> Option<Warning> {
    if service != Service::Running {
        return None;
    }
    let Some(refreshed) = refreshed else {
        return Some(Warning::PullRequestsNeverRefreshed);
    };
    let age = now.duration_since(refreshed).unwrap_or_default();
    (age > limit).then_some(Warning::PullRequestsNotRefreshed { age })
}
