#[cfg(test)]
mod tests;

use environment::{CommandRunner, EnvironmentClient, SourceFailure};
use serde_json::Value;

const LISTS: [(&str, &str); 2] = [
    ("mine", "is:pr is:open author:@me archived:false"),
    (
        "reviewing",
        "is:pr is:open review-requested:@me archived:false",
    ),
];

const PULL: &str = concat!(
    " fragment pull on PullRequest {",
    " repository { nameWithOwner } number title url state isDraft reviewDecision mergeStateStatus",
    " commits(last: 1) { nodes { commit { statusCheckRollup { state } } } } }"
);

pub struct GitHubPullRequestClient<'a> {
    pub runner: &'a dyn CommandRunner,
}

impl EnvironmentClient for GitHubPullRequestClient<'_> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        let answer = self.runner.run(&["gh", "api", "graphql", "-f", &query()])?;
        let page: Option<Value> = serde_json::from_str(&answer).ok();
        Ok(page.map_or(answer, |page| page.to_string()))
    }
}

fn query() -> String {
    let searches: String = LISTS
        .iter()
        .map(|(name, search)| {
            format!(
                concat!(
                    r#" {}: search(type: ISSUE, first: 100, query: "{}")"#,
                    " {{ issueCount pageInfo {{ hasNextPage endCursor }} nodes {{ ...pull }} }}"
                ),
                name, search
            )
        })
        .collect();
    format!("query={{{searches} }}{PULL}")
}
