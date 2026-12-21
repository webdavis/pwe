use super::GitHubPullRequestEnvironmentFactMapper;
use environment::{
    CommandRunner, EnvironmentClient, EnvironmentFact, EnvironmentFactMapper, FactIdentity,
    FactValue, FailureKind, Inspection, InspectionFailure, SourceFailure, Subject,
};
use serde_json::{Value, json};
use std::cell::Cell;
use std::time::SystemTime;

fn lantern(number: u64) -> Subject {
    Subject::PullRequest {
        repository: "example-owner/lantern".to_string(),
        number,
    }
}

fn fact(subject: &Subject, key: &str, value: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: subject.clone(),
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn pull_request(number: u64) -> Value {
    json!({
        "repository": {"nameWithOwner": "example-owner/lantern"},
        "number": number,
        "title": "Add a lamp to the porch",
        "url": format!("https://github.com/example-owner/lantern/pull/{number}"),
        "state": "OPEN",
        "isDraft": false,
        "reviewDecision": "CHANGES_REQUESTED",
        "mergeStateStatus": "BLOCKED",
        "commits": {"nodes": [{"commit": {"statusCheckRollup": {"state": "PENDING"}}}]}
    })
}

fn answer(mine: Vec<Value>, reviewing: Vec<Value>) -> String {
    json!({"data": {
        "mine": {"issueCount": mine.len(), "nodes": mine},
        "reviewing": {"issueCount": reviewing.len(), "nodes": reviewing}
    }})
    .to_string()
}

fn mapped(answer: &str) -> Inspection {
    GitHubPullRequestEnvironmentFactMapper.map(answer, SystemTime::UNIX_EPOCH)
}

#[test]
fn map_reads_each_of_my_open_pull_requests_as_what_github_said_in_lower_case_words() {
    let inspection = mapped(&answer(vec![pull_request(25)], vec![]));

    let pull = lantern(25);
    assert_eq!(
        inspection,
        Inspection {
            facts: vec![
                fact(&pull, "pull_request.state", "open"),
                fact(&pull, "pull_request.draft", "false"),
                fact(&pull, "pull_request.review_decision", "changes_requested"),
                fact(&pull, "pull_request.merge_state", "blocked"),
                fact(&pull, "pull_request.checks", "pending"),
                fact(&pull, "pull_request.review_requested", "false"),
                fact(&pull, "pull_request.title", "Add a lamp to the porch"),
                fact(
                    &pull,
                    "pull_request.url",
                    "https://github.com/example-owner/lantern/pull/25"
                ),
            ],
            failures: vec![],
        }
    );
}

#[test]
fn a_review_decision_or_checks_github_leaves_null_are_absent() {
    let mut pull_request = pull_request(25);
    pull_request["reviewDecision"] = Value::Null;
    pull_request["commits"]["nodes"][0]["commit"]["statusCheckRollup"] = Value::Null;

    let keys: Vec<String> = mapped(&answer(vec![pull_request], vec![]))
        .facts
        .into_iter()
        .map(|fact| fact.identity.key)
        .collect();

    assert_eq!(
        keys,
        [
            "pull_request.state",
            "pull_request.draft",
            "pull_request.merge_state",
            "pull_request.review_requested",
            "pull_request.title",
            "pull_request.url",
        ]
    );
}

#[test]
fn map_reads_the_saved_real_answer_from_github() {
    let inspection = mapped(include_str!("pull_requests.json"));

    let failing = lantern(25);
    let passing = lantern(20);
    let draft = Subject::PullRequest {
        repository: "example-owner/harbor".to_string(),
        number: 1,
    };
    assert_eq!(
        inspection,
        Inspection {
            facts: vec![
                fact(&failing, "pull_request.state", "open"),
                fact(&failing, "pull_request.draft", "false"),
                fact(&failing, "pull_request.merge_state", "unstable"),
                fact(&failing, "pull_request.checks", "failure"),
                fact(&failing, "pull_request.review_requested", "false"),
                fact(&failing, "pull_request.title", "Add a lamp to the porch"),
                fact(
                    &failing,
                    "pull_request.url",
                    "https://github.com/example-owner/lantern/pull/25"
                ),
                fact(&passing, "pull_request.state", "open"),
                fact(&passing, "pull_request.draft", "false"),
                fact(&passing, "pull_request.merge_state", "clean"),
                fact(&passing, "pull_request.checks", "success"),
                fact(&passing, "pull_request.review_requested", "false"),
                fact(
                    &passing,
                    "pull_request.title",
                    "Keep the porch lamp on at night"
                ),
                fact(
                    &passing,
                    "pull_request.url",
                    "https://github.com/example-owner/lantern/pull/20"
                ),
                fact(&draft, "pull_request.state", "open"),
                fact(&draft, "pull_request.draft", "true"),
                fact(&draft, "pull_request.merge_state", "unknown"),
                fact(&draft, "pull_request.review_requested", "false"),
                fact(&draft, "pull_request.title", "Paint the harbor wall"),
                fact(
                    &draft,
                    "pull_request.url",
                    "https://github.com/example-owner/harbor/pull/1"
                ),
            ],
            failures: vec![],
        }
    );
}

#[test]
fn a_pull_request_where_my_review_is_requested_says_so() {
    let inspection = mapped(&answer(vec![], vec![pull_request(7)]));

    assert!(
        inspection
            .facts
            .contains(&fact(&lantern(7), "pull_request.review_requested", "true"))
    );
}

#[test]
fn an_answer_that_carries_errors_is_refused_even_beside_data() {
    let mut answer: Value = serde_json::from_str(&answer(vec![pull_request(25)], vec![])).unwrap();
    answer["errors"] = json!([
        {"message": "API rate limit exceeded"},
        {"message": "Something went wrong"}
    ]);

    let inspection = mapped(&answer.to_string());

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![],
            failures: vec![InspectionFailure {
                identity: None,
                kind: FailureKind::Refused,
                message: "gh api graphql: API rate limit exceeded; Something went wrong"
                    .to_string(),
            }],
        }
    );
}

#[test]
fn an_answer_it_cannot_understand_is_unreadable() {
    let mut nameless = pull_request(25);
    nameless["repository"] = Value::Null;

    for answer in [
        "gh: not json".to_string(),
        json!({"data": {"mine": {"nodes": []}}}).to_string(),
        answer(vec![nameless], vec![]),
    ] {
        assert_eq!(
            mapped(&answer),
            Inspection {
                facts: vec![],
                failures: vec![InspectionFailure {
                    identity: None,
                    kind: FailureKind::Unreadable,
                    message: "gh api graphql: unreadable answer".to_string(),
                }],
            }
        );
    }
}

#[test]
fn what_github_reports_is_about_pull_requests() {
    let reports = GitHubPullRequestEnvironmentFactMapper::reports;

    assert!(reports(&lantern(25)));
    assert!(!reports(&Subject::Folder {
        path: "/work".to_string(),
    }));
    assert!(!reports(&Subject::Machine));
}

#[test]
fn fewer_pull_requests_than_github_counted_fail_the_whole_answer() {
    let short = page(
        Some((112, vec![pull_request(25)])),
        Some((1, vec![pull_request(7)])),
    );

    let inspection = mapped(&short);

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![],
            failures: vec![InspectionFailure {
                identity: None,
                kind: FailureKind::Lost,
                message: "gh api graphql: read 1 of 112 open pull requests of mine".to_string(),
            }],
        }
    );
}

fn page(mine: Option<(u64, Vec<Value>)>, reviewing: Option<(u64, Vec<Value>)>) -> String {
    let list = |(counted, nodes): (u64, Vec<Value>)| json!({"issueCount": counted, "nodes": nodes});
    let mut data = serde_json::Map::new();
    if let Some(mine) = mine {
        data.insert("mine".to_string(), list(mine));
    }
    if let Some(reviewing) = reviewing {
        data.insert("reviewing".to_string(), list(reviewing));
    }
    json!({"data": data}).to_string()
}

#[test]
fn map_reads_the_pull_requests_on_every_page_of_an_answer() {
    let pages = [
        page(
            Some((2, vec![pull_request(25)])),
            Some((1, vec![pull_request(7)])),
        ),
        page(Some((2, vec![pull_request(26)])), None),
    ]
    .join("\n");

    let inspection = mapped(&pages);

    let read = |number: u64| {
        inspection
            .facts
            .contains(&fact(&lantern(number), "pull_request.state", "open"))
    };
    assert_eq!(inspection.failures, vec![]);
    assert!(read(25) && read(26) && read(7), "{:?}", inspection.facts);
}

#[test]
fn a_later_page_that_carries_errors_refuses_the_whole_answer() {
    let pages = format!(
        "{}\n{}",
        page(Some((2, vec![pull_request(25)])), Some((0, vec![]))),
        json!({"errors": [{"message": "API rate limit exceeded"}]})
    );

    let inspection = mapped(&pages);

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![],
            failures: vec![InspectionFailure {
                identity: None,
                kind: FailureKind::Refused,
                message: "gh api graphql: API rate limit exceeded".to_string(),
            }],
        }
    );
}

#[test]
fn a_later_page_it_cannot_understand_makes_the_whole_answer_unreadable() {
    let pages = format!(
        "{}\ngh: not json",
        page(Some((1, vec![pull_request(25)])), Some((0, vec![])))
    );

    let inspection = mapped(&pages);

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![],
            failures: vec![InspectionFailure {
                identity: None,
                kind: FailureKind::Unreadable,
                message: "gh api graphql: unreadable answer".to_string(),
            }],
        }
    );
}

struct RunnerSpy {
    asked: Cell<usize>,
}

impl CommandRunner for RunnerSpy {
    fn run(&self, _words: &[&str]) -> Result<String, SourceFailure> {
        self.asked.set(self.asked.get() + 1);
        let more = self.asked.get() == 1;
        Ok(json!({"data": {"mine": {
            "issueCount": 0,
            "pageInfo": {"hasNextPage": more, "endCursor": "c1"},
            "nodes": []
        }}})
        .to_string())
    }
}

#[test]
fn with_client_pairs_the_mapper_with_a_client_that_reads_every_page() {
    let runner = RunnerSpy {
        asked: Cell::new(0),
    };
    let (client, _) = GitHubPullRequestEnvironmentFactMapper::with_client(&runner);

    let fetched = client.fetch();

    assert_eq!(fetched.map(|pages| pages.lines().count()), Ok(2));
    assert_eq!(runner.asked.get(), 2);
}
