mod client;
#[cfg(test)]
mod tests;

pub use client::GitHubPullRequestClient;
use environment::{
    CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject,
};
use serde_json::Value;
use std::time::SystemTime;

pub struct GitHubPullRequestEnvironmentFactMapper;

impl GitHubPullRequestEnvironmentFactMapper {
    pub fn with_client(runner: &dyn CommandRunner) -> (GitHubPullRequestClient<'_>, Self) {
        (GitHubPullRequestClient { runner }, Self)
    }

    pub fn reports(subject: &Subject) -> bool {
        matches!(subject, Subject::PullRequest { .. })
    }
}

impl EnvironmentFactMapper for GitHubPullRequestEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        let pages: Vec<Value> = serde_json::Deserializer::from_str(answer)
            .into_iter()
            .collect::<Result<_, _>>()
            .unwrap_or_default();
        for page in &pages {
            if let Some(Value::Array(errors)) = page.get("errors") {
                let messages: Vec<&str> = errors
                    .iter()
                    .filter_map(|error| error.get("message")?.as_str())
                    .collect();
                return Err(failure(FailureKind::Refused, &messages.join("; ")));
            }
        }
        read(&pages, observed)
            .unwrap_or_else(|| Err(failure(FailureKind::Unreadable, "unreadable answer")))
    }
}

fn failure(kind: FailureKind, message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind,
        message: format!("gh api graphql: {message}"),
    }
}

fn read(
    pages: &[Value],
    observed: SystemTime,
) -> Option<Result<Vec<EnvironmentFact>, InspectionFailure>> {
    let mut facts = vec![];
    for (list, requested, named) in [
        ("mine", false, "open pull requests of mine"),
        (
            "reviewing",
            true,
            "open pull requests where my review is requested",
        ),
    ] {
        let (mut read, mut total) = (0, None);
        for search in pages
            .iter()
            .filter_map(|page| page.pointer(&format!("/data/{list}")))
        {
            let nodes = search.get("nodes")?.as_array()?;
            for node in nodes {
                facts.extend(pull_request(node, requested, observed)?);
            }
            read += nodes.len() as u64;
            total = Some(search.get("issueCount")?.as_u64()?);
        }
        let total = total?;
        if read < total {
            return Some(Err(failure(
                FailureKind::Lost,
                &format!("read {read} of {total} {named}"),
            )));
        }
    }
    Some(Ok(facts))
}

fn pull_request(
    node: &Value,
    requested: bool,
    observed: SystemTime,
) -> Option<Vec<EnvironmentFact>> {
    let subject = Subject::PullRequest {
        repository: text(node.pointer("/repository/nameWithOwner")?)?,
        number: node.get("number")?.as_u64()?,
    };
    let checks = match node.pointer("/commits/nodes/0/commit/statusCheckRollup")? {
        Value::Null => None,
        rollup => Some(word(rollup.get("state")?)?),
    };
    let values = [
        ("pull_request.state", Some(word(node.get("state")?)?)),
        (
            "pull_request.draft",
            Some(node.get("isDraft")?.as_bool()?.to_string()),
        ),
        (
            "pull_request.review_decision",
            word_or_null(node.get("reviewDecision")?)?,
        ),
        (
            "pull_request.merge_state",
            Some(word(node.get("mergeStateStatus")?)?),
        ),
        ("pull_request.checks", checks),
        ("pull_request.review_requested", Some(requested.to_string())),
        ("pull_request.title", Some(text(node.get("title")?)?)),
        ("pull_request.url", Some(text(node.get("url")?)?)),
    ];
    Some(
        values
            .into_iter()
            .filter_map(|(key, value)| {
                Some(EnvironmentFact {
                    identity: FactIdentity {
                        subject: subject.clone(),
                        key: key.to_string(),
                    },
                    value: FactValue::Text(value?),
                    observed,
                    since: None,
                })
            })
            .collect(),
    )
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

fn word(value: &Value) -> Option<String> {
    value.as_str().map(str::to_lowercase)
}

fn word_or_null(value: &Value) -> Option<Option<String>> {
    match value {
        Value::Null => Some(None),
        other => word(other).map(Some),
    }
}
