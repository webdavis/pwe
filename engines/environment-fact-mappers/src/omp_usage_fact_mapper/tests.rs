use super::OmpUsageEnvironmentFactMapper;
use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, InspectionFailure, Subject,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

const FETCHED_MS: u64 = 1_765_670_460_000;

fn limit(window: &str, used_fraction: f64) -> Value {
    json!({
        "id": format!("anthropic:{window}"),
        "scope": {"provider": "anthropic", "windowId": window, "shared": true},
        "window": {"id": window, "label": window},
        "amount": {"usedFraction": used_fraction, "unit": "percent"},
        "status": "ok"
    })
}

fn report(limits: Vec<Value>) -> Value {
    json!({
        "provider": "anthropic",
        "fetchedAt": FETCHED_MS,
        "limits": limits,
        "metadata": {"email": "me@example.com", "credentialId": 1}
    })
}

fn answer(reports: Vec<Value>) -> String {
    json!({
        "generatedAt": FETCHED_MS + 40_000,
        "reports": reports,
        "accountsWithoutUsage": [],
        "disabledCredentials": []
    })
    .to_string()
}

fn mapped(answer: &str) -> (Vec<EnvironmentFact>, Vec<InspectionFailure>) {
    OmpUsageEnvironmentFactMapper.map(answer)
}

fn fact(key: &str, value: FactValue) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Account {
                provider: "anthropic".to_string(),
                account: "me@example.com".to_string(),
            },
            key: key.to_string(),
        },
        value,
        observed: SystemTime::UNIX_EPOCH + Duration::from_millis(FETCHED_MS),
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

#[test]
fn a_limit_omp_names_a_tier_for_is_the_quota_of_that_tier_in_its_window() {
    let mut tiered = limit("7d", 0.055);
    tiered["scope"]["tier"] = json!("fable");

    let (facts, _) = mapped(&answer(vec![report(vec![limit("7d", 0.77), tiered])]));

    assert_eq!(
        facts,
        vec![
            fact("quota.7d", numbers(&[("used_percent", 77.0)])),
            fact("quota.7d.fable", numbers(&[("used_percent", 5.5)])),
        ]
    );
}

#[test]
fn a_quota_holds_how_long_its_window_lasts_and_when_it_resets_as_omp_says() {
    let mut timed = limit("5h", 0.42);
    timed["window"]["durationMs"] = json!(18_000_000);
    timed["window"]["resetsAt"] = json!(1_765_677_600_000_u64);

    let (facts, _) = mapped(&answer(vec![report(vec![timed])]));

    assert_eq!(
        facts,
        vec![fact(
            "quota.5h",
            numbers(&[
                ("duration_ms", 18_000_000.0),
                ("resets_at_ms", 1_765_677_600_000.0),
                ("used_percent", 42.0),
            ])
        )]
    );
}

#[test]
fn the_plan_of_an_account_is_the_subscription_plan_omp_names() {
    let mut planned = report(vec![]);
    planned["metadata"]["subscriptionPlan"] = json!("Max 20x");
    planned["metadata"]["planType"] = json!("max");

    let (facts, _) = mapped(&answer(vec![planned]));

    assert_eq!(
        facts,
        vec![fact("quota.plan", FactValue::Text("Max 20x".to_string()))]
    );
}

#[test]
fn the_plan_of_an_account_without_a_subscription_plan_is_its_plan_type() {
    let mut planned = report(vec![]);
    planned["metadata"]["planType"] = json!("pro");

    let (facts, _) = mapped(&answer(vec![planned]));

    assert_eq!(
        facts,
        vec![fact("quota.plan", FactValue::Text("pro".to_string()))]
    );
}

#[test]
fn an_account_omp_gives_no_email_for_is_named_by_its_credential() {
    let mut unnamed = report(vec![limit("5h", 0.42)]);
    unnamed["metadata"] = json!({"credentialId": 3});

    let (facts, _) = mapped(&answer(vec![unnamed]));

    let subjects: Vec<Subject> = facts
        .into_iter()
        .map(|fact| fact.identity.subject)
        .collect();
    assert_eq!(
        subjects,
        [Subject::Account {
            provider: "anthropic".to_string(),
            account: "credential 3".to_string(),
        }]
    );
}

#[test]
fn a_limit_omp_gives_no_window_or_no_used_fraction_for_is_left_out() {
    let mut unmeasured = limit("7d", 0.0);
    unmeasured["amount"] = json!({"unit": "percent"});
    let mut windowless = limit("1d", 0.5);
    windowless["window"] = Value::Null;

    let (facts, _) = mapped(&answer(vec![report(vec![
        limit("5h", 0.42),
        unmeasured,
        windowless,
    ])]));

    assert_eq!(
        facts,
        vec![fact("quota.5h", numbers(&[("used_percent", 42.0)]))]
    );
}

#[test]
fn an_answer_it_cannot_understand_is_unreadable() {
    let mut untimed = report(vec![limit("5h", 0.42)]);
    untimed["fetchedAt"] = Value::Null;
    let mut unlisted = report(vec![]);
    unlisted["limits"] = json!("none");
    let mut providerless = report(vec![limit("5h", 0.42)]);
    providerless["provider"] = Value::Null;

    for unreadable in [
        "omp: not json".to_string(),
        json!({"accountsWithoutUsage": []}).to_string(),
        answer(vec![report(vec![limit("5h", 0.42)]), untimed]),
        answer(vec![unlisted]),
        answer(vec![providerless]),
    ] {
        assert_eq!(
            mapped(&unreadable),
            (
                vec![],
                vec![InspectionFailure {
                    identity: None,
                    kind: FailureKind::Unreadable,
                    message: "omp usage --json: unreadable answer".to_string(),
                }]
            ),
            "{unreadable}"
        );
    }
}

fn with(answer: &str, list: &str, entries: Value) -> String {
    let mut answer: Value = serde_json::from_str(answer).unwrap();
    answer[list] = entries;
    answer.to_string()
}

fn failure(kind: FailureKind, message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind,
        message: message.to_string(),
    }
}

#[test]
fn an_account_omp_has_no_usage_for_is_a_failure_naming_it_beside_the_usage_of_the_others() {
    let answer = with(
        &answer(vec![report(vec![limit("5h", 0.42)])]),
        "accountsWithoutUsage",
        json!([{"provider": "openai-codex", "type": "oauth", "email": "other@example.com"}]),
    );

    let mapped = mapped(&answer);

    assert_eq!(
        mapped,
        (
            vec![fact("quota.5h", numbers(&[("used_percent", 42.0)]))],
            vec![failure(
                FailureKind::Unavailable,
                "omp usage --json: no usage for the openai-codex account other@example.com"
            )]
        )
    );
}

#[test]
fn an_account_omp_has_no_usage_for_because_the_provider_rejected_its_login_says_so() {
    let answer = with(
        &answer(vec![]),
        "accountsWithoutUsage",
        json!([{
            "provider": "anthropic",
            "type": "oauth",
            "email": "other@example.com",
            "usageAuthRejected": 401
        }]),
    );

    let (_, failures) = mapped(&answer);

    assert_eq!(
        failures,
        vec![failure(
            FailureKind::Unavailable,
            "omp usage --json: no usage for the anthropic account other@example.com: usage auth rejected (401)"
        )]
    );
}

#[test]
fn an_account_omp_disabled_is_a_failure_saying_why() {
    let answer = with(
        &answer(vec![]),
        "disabledCredentials",
        json!([{
            "id": 4,
            "provider": "anthropic",
            "type": "oauth",
            "cause": "refresh token rejected",
            "email": "other@example.com"
        }]),
    );

    let (_, failures) = mapped(&answer);

    assert_eq!(
        failures,
        vec![failure(
            FailureKind::Refused,
            "omp usage --json: the anthropic account other@example.com is disabled: refresh token rejected"
        )]
    );
}

#[test]
fn an_account_an_organisation_policy_rejected_is_a_failure_saying_so() {
    let answer = with(
        &answer(vec![]),
        "orgPolicyRejectedAccounts",
        json!([{
            "provider": "anthropic",
            "type": "oauth",
            "email": "other@example.com",
            "status": "rejected by org policy",
            "eligible": false,
            "blockedUntilMs": 1_765_700_000_000_u64
        }]),
    );

    let (_, failures) = mapped(&answer);

    assert_eq!(
        failures,
        vec![failure(
            FailureKind::Refused,
            "omp usage --json: the anthropic account other@example.com: rejected by org policy"
        )]
    );
}

#[test]
fn an_account_omp_lists_without_an_email_is_named_by_its_account_id() {
    let answer = with(
        &answer(vec![]),
        "accountsWithoutUsage",
        json!([{"provider": "anthropic", "type": "oauth", "accountId": "acct-0001"}]),
    );

    let (_, failures) = mapped(&answer);

    assert_eq!(
        failures,
        vec![failure(
            FailureKind::Unavailable,
            "omp usage --json: no usage for the anthropic account acct-0001"
        )]
    );
}

#[test]
fn an_account_omp_lists_without_an_email_or_an_account_id_is_said_to_be_unnamed() {
    let answer = with(
        &answer(vec![]),
        "accountsWithoutUsage",
        json!([{"provider": "anthropic", "type": "api_key"}]),
    );

    let (_, failures) = mapped(&answer);

    assert_eq!(
        failures,
        vec![failure(
            FailureKind::Unavailable,
            "omp usage --json: no usage for an unnamed anthropic account"
        )]
    );
}

#[test]
fn usage_omp_names_no_account_for_is_a_failure_beside_the_usage_of_the_others() {
    let mut unnamed = report(vec![limit("7d", 0.77)]);
    unnamed["provider"] = json!("openai-codex");
    unnamed["metadata"] = json!({"planType": "pro"});

    let mapped = mapped(&answer(vec![unnamed, report(vec![limit("5h", 0.42)])]));

    assert_eq!(
        mapped,
        (
            vec![fact("quota.5h", numbers(&[("used_percent", 42.0)]))],
            vec![failure(
                FailureKind::Lost,
                "omp usage --json: the usage of an unnamed openai-codex account cannot be saved"
            )]
        )
    );
}

#[test]
fn the_saved_example_answer_maps_to_the_saved_example_facts_and_failures() {
    let (facts, failures) = mapped(include_str!("../../../../contract/omp-usage-answer.json"));

    let failures: Vec<Box<dyn std::error::Error>> = failures
        .into_iter()
        .map(|failure| Box::new(failure) as Box<dyn std::error::Error>)
        .collect();
    assert_eq!(
        format!("{}\n", environment_json::encode(&facts, &failures)),
        include_str!("../../../../contract/omp-usage-answer-facts.json")
    );
}
