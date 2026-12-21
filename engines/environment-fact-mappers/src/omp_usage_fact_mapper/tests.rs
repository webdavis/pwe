use super::OmpUsageEnvironmentFactMapper;
use environment::{EnvironmentFact, FactIdentity, FactValue, InspectionFailure, Subject};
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
