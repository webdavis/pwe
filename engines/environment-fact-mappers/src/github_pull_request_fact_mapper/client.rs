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

const PAGES_GITHUB_SEARCHES: usize = 10;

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
        let mut unread: Vec<Unread> = LISTS
            .iter()
            .map(|(name, search)| Unread {
                name,
                search,
                after: None,
            })
            .collect();
        let mut pages = vec![];
        while !unread.is_empty() && pages.len() < PAGES_GITHUB_SEARCHES {
            let answer = self
                .runner
                .run(&["gh", "api", "graphql", "-f", &query(&unread)])?;
            let page: Option<Value> = serde_json::from_str(&answer).ok();
            unread.retain_mut(|list| {
                list.after = page.as_ref().and_then(|page| next(page, list.name));
                list.after.is_some()
            });
            pages.push(page.map_or(answer, |page| page.to_string()));
        }
        Ok(pages.join("\n"))
    }
}

struct Unread {
    name: &'static str,
    search: &'static str,
    after: Option<String>,
}

fn next(page: &Value, list: &str) -> Option<String> {
    let info = page.pointer(&format!("/data/{list}/pageInfo"))?;
    info.get("hasNextPage")?.as_bool()?.then_some(())?;
    Some(info.get("endCursor")?.as_str()?.to_string())
}

fn query(unread: &[Unread]) -> String {
    let searches: String = unread
        .iter()
        .map(|list| {
            let after = list
                .after
                .as_deref()
                .map(|cursor| format!(", after: {}", Value::from(cursor)))
                .unwrap_or_default();
            format!(
                concat!(
                    r#" {}: search(type: ISSUE, first: 100{}, query: "{}")"#,
                    " {{ issueCount pageInfo {{ hasNextPage endCursor }} nodes {{ ...pull }} }}"
                ),
                list.name, after, list.search
            )
        })
        .collect();
    format!("query={{{searches} }}{PULL}")
}
