use super::CodexUsageEnvironmentFactMapper;
use environment::{
    CommandConversation, EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue,
    FailureKind, InspectionFailure, SourceFailure, Subject,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

const ASKED_S: u64 = 1_765_670_500;
const RESETS_S: u64 = 1_765_674_000;

fn asked() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(ASKED_S)
}

fn chatgpt() -> Value {
    json!({"type": "chatgpt", "email": "me@example.com", "planType": "pro", "workspaceName": null})
}

fn window(used_percent: u64, minutes: u64) -> Value {
    json!({"usedPercent": used_percent, "windowDurationMins": minutes, "resetsAt": RESETS_S})
}

fn answer(account: Value, primary: Value, secondary: Value) -> String {
    [
        json!({"id": 0, "result": {"userAgent": "codex"}}),
        json!({"id": 1, "result": {"account": account, "requiresOpenaiAuth": true}}),
        json!({"id": 2, "result": {
            "rateLimits": {
                "limitId": "codex",
                "limitName": null,
                "primary": primary,
                "secondary": secondary,
                "planType": "pro"
            },
            "accountId": "acct-0002"
        }}),
    ]
    .map(|line| line.to_string())
    .join("\n")
}

fn mapped(answer: &str) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
    CodexUsageEnvironmentFactMapper.map(answer, asked())
}

fn fact(key: &str, value: FactValue) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Account {
                provider: "openai-codex".to_string(),
                account: "me@example.com".to_string(),
            },
            key: key.to_string(),
        },
        value,
        observed: asked(),
        since: None,
    }
}

fn numbers(named: &[(&str, f64)]) -> FactValue {
    FactValue::Pieces(
        named
            .iter()
            .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn plan() -> EnvironmentFact {
    fact("quota.plan", FactValue::Text("pro".to_string()))
}

#[test]
fn a_quota_from_codex_holds_how_long_its_window_lasts_and_when_it_resets() {
    let facts = mapped(&answer(chatgpt(), window(31, 300), Value::Null));

    assert_eq!(
        facts,
        Ok(vec![
            plan(),
            fact(
                "quota.5h",
                numbers(&[
                    ("duration_ms", 18_000_000.0),
                    ("resets_at_ms", 1_765_674_000_000.0),
                    ("used_percent", 31.0),
                ])
            )
        ])
    );
}

#[test]
fn a_window_of_a_day_or_longer_is_named_in_whole_days_as_omp_names_it() {
    let facts = mapped(&answer(chatgpt(), window(77, 10_080), Value::Null));

    assert_eq!(
        facts,
        Ok(vec![
            plan(),
            fact(
                "quota.7d",
                numbers(&[
                    ("duration_ms", 604_800_000.0),
                    ("resets_at_ms", 1_765_674_000_000.0),
                    ("used_percent", 77.0),
                ])
            )
        ])
    );
}

fn keys(facts: Result<Vec<EnvironmentFact>, InspectionFailure>) -> Vec<String> {
    facts
        .unwrap()
        .into_iter()
        .map(|fact| fact.identity.key)
        .collect()
}

#[test]
fn a_window_length_between_whole_hours_or_days_is_rounded_as_omp_rounds_it() {
    let hours = mapped(&answer(chatgpt(), window(1, 90), Value::Null));
    let days = mapped(&answer(chatgpt(), window(1, 2_160), Value::Null));

    assert_eq!(
        [keys(hours), keys(days)],
        [
            vec!["quota.plan".to_string(), "quota.2h".to_string()],
            vec!["quota.plan".to_string(), "quota.2d".to_string()]
        ]
    );
}

#[test]
fn a_window_shorter_than_half_an_hour_is_named_one_hour_as_omp_names_it() {
    let facts = mapped(&answer(chatgpt(), window(1, 20), Value::Null));

    assert_eq!(
        keys(facts),
        vec!["quota.plan".to_string(), "quota.1h".to_string()]
    );
}

#[test]
fn the_secondary_window_from_codex_is_a_quota_too() {
    let facts = mapped(&answer(chatgpt(), window(31, 300), window(77, 10_080)));

    assert_eq!(
        keys(facts),
        vec![
            "quota.plan".to_string(),
            "quota.5h".to_string(),
            "quota.7d".to_string()
        ]
    );
}

#[test]
fn a_quota_codex_gives_no_reset_time_for_has_none() {
    let without_reset = json!({"usedPercent": 5, "windowDurationMins": 300, "resetsAt": null});

    let facts = mapped(&answer(chatgpt(), without_reset, Value::Null));

    assert_eq!(
        facts,
        Ok(vec![
            plan(),
            fact(
                "quota.5h",
                numbers(&[("duration_ms", 18_000_000.0), ("used_percent", 5.0)])
            )
        ])
    );
}

#[test]
fn a_window_codex_gives_no_length_for_is_named_by_its_place_as_omp_names_it() {
    let without_length =
        json!({"usedPercent": 5, "windowDurationMins": null, "resetsAt": RESETS_S});

    let facts = mapped(&answer(chatgpt(), Value::Null, without_length));

    assert_eq!(
        facts,
        Ok(vec![
            plan(),
            fact(
                "quota.secondary",
                numbers(&[("resets_at_ms", 1_765_674_000_000.0), ("used_percent", 5.0)])
            )
        ])
    );
}

#[test]
fn the_plan_of_the_account_is_the_plan_codex_names() {
    let facts = mapped(&answer(chatgpt(), Value::Null, Value::Null));

    assert_eq!(facts, Ok(vec![plan()]));
}

fn failure(kind: FailureKind, message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind,
        message: format!("codex app-server: {message}"),
    }
}

#[test]
fn an_answer_pwe_cannot_understand_is_unreadable() {
    assert_eq!(
        mapped("not json"),
        Err(failure(FailureKind::Unreadable, "unreadable answer"))
    );
}

#[test]
fn an_answer_with_a_window_codex_gives_no_use_for_is_unreadable() {
    let without_use = json!({"usedPercent": null, "windowDurationMins": 300, "resetsAt": RESETS_S});

    assert_eq!(
        mapped(&answer(chatgpt(), without_use, Value::Null)),
        Err(failure(FailureKind::Unreadable, "unreadable answer"))
    );
}

#[test]
fn an_error_answer_from_codex_is_a_failure_carrying_its_message() {
    let refused = [
        json!({"id": 0, "result": {"userAgent": "codex"}}),
        json!({"id": 1, "result": {"account": chatgpt(), "requiresOpenaiAuth": true}}),
        json!({"id": 2, "error": {
            "code": -32600,
            "message": "chatgpt authentication required to read rate limits"
        }}),
    ]
    .map(|line| line.to_string())
    .join("\n");

    assert_eq!(
        mapped(&refused),
        Err(failure(
            FailureKind::Refused,
            "chatgpt authentication required to read rate limits"
        ))
    );
}

#[test]
fn codex_not_logged_in_is_a_failure_saying_so() {
    assert_eq!(
        mapped(&answer(Value::Null, window(31, 300), Value::Null)),
        Err(failure(FailureKind::Refused, "Codex is not logged in"))
    );
}

#[test]
fn codex_logged_in_without_a_chatgpt_plan_is_a_failure_saying_how_it_is_logged_in() {
    assert_eq!(
        mapped(&answer(
            json!({"type": "apiKey"}),
            window(31, 300),
            Value::Null
        )),
        Err(failure(
            FailureKind::Refused,
            "Codex is logged in with apiKey, not a ChatGPT plan"
        ))
    );
}

#[test]
fn a_chatgpt_account_codex_gives_no_email_for_is_a_failure_and_its_usage_is_not_saved() {
    assert_eq!(
        mapped(&answer(
            json!({"type": "chatgpt", "email": null, "planType": "pro"}),
            window(31, 300),
            Value::Null
        )),
        Err(failure(
            FailureKind::Lost,
            "Codex did not say which ChatGPT account it is logged in as"
        ))
    );
}

struct ConversationNeverHad;

impl CommandConversation for ConversationNeverHad {
    fn converse(
        &self,
        _words: &[&str],
        _said: &[&str],
        _heard_enough: &dyn Fn(&[String]) -> bool,
        _within: Duration,
    ) -> Result<Vec<String>, SourceFailure> {
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "never had".to_string(),
        })
    }
}

#[test]
fn the_conversation_with_codex_is_heard_out_once_both_questions_are_answered() {
    let (client, _) = CodexUsageEnvironmentFactMapper::with_client(&ConversationNeverHad);
    let heard_out = |lines: &[Value]| {
        let lines: Vec<String> = lines.iter().map(Value::to_string).collect();
        (client.heard_enough)(&lines)
    };
    let initialized = json!({"id": 0, "result": {}});
    let account = json!({"id": 1, "result": {}});
    let limits = json!({"id": 2, "error": {"message": "no"}});
    let notice = json!({"method": "account/updated", "params": {}});

    assert_eq!(
        [
            heard_out(&[initialized.clone(), account.clone()]),
            heard_out(&[initialized, limits.clone()]),
            heard_out(&[limits, notice, account]),
        ],
        [false, false, true]
    );
}

#[test]
fn the_client_asks_codex_app_server_who_the_account_is_and_then_its_limits() {
    let (client, _) = CodexUsageEnvironmentFactMapper::with_client(&ConversationNeverHad);
    let said: Vec<Value> = client
        .said
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();

    assert_eq!(client.command, ["codex", "app-server"]);
    assert_eq!(
        said,
        vec![
            json!({"method": "initialize", "id": 0, "params": {"clientInfo": {
                "name": "pwe",
                "version": env!("CARGO_PKG_VERSION")
            }}}),
            json!({"method": "initialized", "params": {}}),
            json!({"method": "account/read", "id": 1, "params": {"refreshToken": false}}),
            json!({"method": "account/rateLimits/read", "id": 2}),
        ]
    );
}

#[test]
fn the_client_gives_codex_ten_seconds_to_answer() {
    let (client, _) = CodexUsageEnvironmentFactMapper::with_client(&ConversationNeverHad);

    assert_eq!(client.within, Duration::from_secs(10));
}

#[test]
fn codex_reports_facts_about_codex_accounts_only() {
    let about = |subject: Subject| FactIdentity {
        subject,
        key: "quota.5h".to_string(),
    };
    let account = |provider: &str| Subject::Account {
        provider: provider.to_string(),
        account: "me@example.com".to_string(),
    };

    assert_eq!(
        [
            about(account("openai-codex")),
            about(account("anthropic")),
            about(Subject::Machine),
        ]
        .map(|identity| CodexUsageEnvironmentFactMapper::reports(&identity)),
        [true, false, false]
    );
}

#[test]
fn the_saved_example_answer_maps_to_the_saved_example_facts() {
    let answer = include_str!("../../../../contract/codex-app-server-answer.jsonl");

    let facts = mapped(answer.trim_end()).unwrap();

    assert_eq!(
        format!("{}\n", environment_json::encode(&facts, &[])),
        include_str!("../../../../contract/codex-app-server-answer-facts.json")
    );
}
