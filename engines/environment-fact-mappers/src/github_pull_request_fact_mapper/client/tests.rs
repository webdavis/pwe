use super::GitHubPullRequestClient;
use environment::{CommandRunner, EnvironmentClient, SourceFailure};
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
