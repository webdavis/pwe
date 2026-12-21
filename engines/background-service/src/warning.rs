#[cfg(test)]
mod tests;

use crate::Service;
use std::time::{Duration, SystemTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    ServiceNeverRan,
    ServiceNotRunning,
    PullRequestsNeverRefreshed,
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
    match refreshed {
        None => Some(Warning::PullRequestsNeverRefreshed),
        Some(_) => None,
    }
}
