mod client;
#[cfg(test)]
mod tests;

use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity,
    FactValue, FailureKind, Inspection, InspectionFailure, Subject,
};
use serde_json::Value;
use std::time::SystemTime;

const COMMAND: &[&str] = &[
    "gh",
    "api",
    "graphql",
    "-f",
    concat!(
        "query={",
        r#" mine: search(type: ISSUE, first: 100, query: "is:pr is:open author:@me archived:false") { issueCount nodes { ...pull } }"#,
        r#" reviewing: search(type: ISSUE, first: 100, query: "is:pr is:open review-requested:@me archived:false") { issueCount nodes { ...pull } }"#,
        " } fragment pull on PullRequest {",
        " repository { nameWithOwner } number title url state isDraft reviewDecision mergeStateStatus",
        " commits(last: 1) { nodes { commit { statusCheckRollup { state } } } } }"
    ),
];

pub struct GitHubPullRequestEnvironmentFactMapper;

impl GitHubPullRequestEnvironmentFactMapper {
    pub fn with_client(runner: &dyn CommandRunner) -> (CommandEnvironmentClient<'_>, Self) {
        (
            CommandEnvironmentClient {
                runner,
                command: COMMAND,
            },
            Self,
        )
    }

    pub fn reports(subject: &Subject) -> bool {
        matches!(subject, Subject::PullRequest { .. })
    }
}

impl EnvironmentFactMapper for GitHubPullRequestEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(&self, answer: &str, observed: SystemTime) -> Inspection {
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
                return failed(FailureKind::Refused, &messages.join("; "));
            }
        }
        read(&pages, observed)
            .unwrap_or_else(|| failed(FailureKind::Unreadable, "unreadable answer"))
    }
}

fn failure(kind: FailureKind, message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind,
        message: format!("gh api graphql: {message}"),
    }
}

fn failed(kind: FailureKind, message: &str) -> Inspection {
    Inspection {
        facts: vec![],
        failures: vec![failure(kind, message)],
    }
}

fn read(pages: &[Value], observed: SystemTime) -> Option<Inspection> {
    let mut inspection = Inspection::default();
    for (list, requested, named) in [
        ("mine", false, "of my open pull requests"),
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
                inspection
                    .facts
                    .extend(pull_request(node, requested, observed)?);
            }
            read += nodes.len() as u64;
            total = Some(search.get("issueCount")?.as_u64()?);
        }
        let total = total?;
        if read < total {
            inspection.failures.push(failure(
                FailureKind::Lost,
                &format!("{} of {total} {named} left out", total - read),
            ));
        }
    }
    Some(inspection)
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
