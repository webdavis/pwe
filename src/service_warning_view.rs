use crate::age::lasted;
use background_service::Warning;

pub fn service_warning_view(warning: Warning) -> String {
    match warning {
        Warning::ServiceNeverRan => "the background service has never run: pull requests and agent processes are not being refreshed".to_string(),
        Warning::ServiceNotRunning => "the background service is not running: pull requests and agent processes are not being refreshed".to_string(),
        Warning::PullRequestsNeverRefreshed => "pull requests have never been refreshed".to_string(),
        Warning::PullRequestsNotRefreshed { age } => {
            format!("pull requests were last refreshed {} ago", lasted(age))
        }
    }
}
