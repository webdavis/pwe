use super::GitHubPullRequestClient;
use environment::{CommandRunner, EnvironmentClient, FailureKind, SourceFailure};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::VecDeque;

struct RunnerSpy {
    asked: RefCell<Vec<Vec<String>>>,
    answers: RefCell<VecDeque<Result<String, SourceFailure>>>,
}

impl CommandRunner for RunnerSpy {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure> {
        self.asked
            .borrow_mut()
            .push(words.iter().map(|word| word.to_string()).collect());
        self.answers
            .borrow_mut()
            .pop_front()
            .expect("an answer for each time github is asked")
    }
}

fn answering(answers: Vec<Result<String, SourceFailure>>) -> RunnerSpy {
    RunnerSpy {
        asked: RefCell::new(vec![]),
        answers: RefCell::new(answers.into()),
    }
}

fn list(more_after: Option<&str>) -> Value {
    json!({
        "issueCount": 1,
        "pageInfo": {"hasNextPage": more_after.is_some(), "endCursor": more_after},
        "nodes": []
    })
}

#[test]
fn fetch_asks_github_once_for_both_lists_when_neither_has_more() {
    let page = json!({"data": {"mine": list(None), "reviewing": list(None)}});
    let runner = answering(vec![Ok(format!("{page}\n"))]);
    let sut = GitHubPullRequestClient { runner: &runner };

    let fetched = sut.fetch();

    assert_eq!(fetched, Ok(page.to_string()));
    let asked = runner.asked.into_inner();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0][..4], ["gh", "api", "graphql", "-f"]);
    for part in [
        "query={",
        r#" mine: search(type: ISSUE, first: 100, query: "is:pr is:open author:@me archived:false")"#,
        r#" reviewing: search(type: ISSUE, first: 100, query: "is:pr is:open review-requested:@me archived:false")"#,
        "pageInfo { hasNextPage endCursor }",
        "fragment pull on PullRequest {",
    ] {
        assert!(asked[0][4].contains(part), "{part} in {}", asked[0][4]);
    }
}

#[test]
fn fetch_asks_again_for_only_the_list_that_has_more_from_where_it_stopped() {
    let first = json!({"data": {"mine": list(Some("c\"1")), "reviewing": list(None)}});
    let second = json!({"data": {"mine": list(Some("c2"))}});
    let third = json!({"data": {"mine": list(None)}});
    let runner = answering(vec![
        Ok(first.to_string()),
        Ok(second.to_string()),
        Ok(third.to_string()),
    ]);
    let sut = GitHubPullRequestClient { runner: &runner };

    let fetched = sut.fetch();

    assert_eq!(fetched, Ok(format!("{first}\n{second}\n{third}")));
    let asked = runner.asked.into_inner();
    assert_eq!(asked.len(), 3);
    assert!(
        asked[1][4].contains(r#" mine: search(type: ISSUE, first: 100, after: "c\"1", query: "#),
        "{}",
        asked[1][4]
    );
    assert!(
        asked[2][4].contains(r#" mine: search(type: ISSUE, first: 100, after: "c2", query: "#),
        "{}",
        asked[2][4]
    );
    assert!(!asked[1][4].contains("reviewing:"), "{}", asked[1][4]);
}

#[test]
fn fetch_fails_when_a_later_page_cannot_be_fetched() {
    let first = json!({"data": {"mine": list(Some("c1")), "reviewing": list(None)}});
    let rate_limited = SourceFailure {
        kind: FailureKind::Refused,
        message: "gh: rate limited".to_string(),
    };
    let runner = answering(vec![Ok(first.to_string()), Err(rate_limited.clone())]);
    let sut = GitHubPullRequestClient { runner: &runner };

    let fetched = sut.fetch();

    assert_eq!(fetched, Err(rate_limited));
}

#[test]
fn fetch_stops_at_the_ten_pages_github_will_search_however_many_more_it_claims() {
    let more = json!({"data": {"mine": list(Some("again"))}});
    let runner = answering(vec![Ok(more.to_string()); 12]);
    let sut = GitHubPullRequestClient { runner: &runner };

    let fetched = sut.fetch();

    assert_eq!(fetched, Ok(vec![more.to_string(); 10].join("\n")));
    assert_eq!(runner.asked.into_inner().len(), 10);
}
