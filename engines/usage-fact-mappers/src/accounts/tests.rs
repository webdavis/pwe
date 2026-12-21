use crate::accounts;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject, to_milliseconds};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};
use usage::{Account, Window};

const MINUTE: Duration = Duration::from_secs(60);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

fn fact(provider: &str, key: &str, value: FactValue, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Account {
                provider: provider.to_string(),
                account: "me@example.com".to_string(),
            },
            key: key.to_string(),
        },
        value,
        observed,
        since: None,
    }
}

fn numbers(pieces: &[(&str, f64)]) -> FactValue {
    FactValue::Pieces(
        pieces
            .iter()
            .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
            .collect::<BTreeMap<_, _>>(),
    )
}

#[test]
fn the_quota_facts_of_a_providers_account_are_its_windows_and_the_newest_says_when_it_was_reported()
{
    let resets_at = now() + 120 * MINUTE;
    let facts = [
        fact(
            "anthropic",
            "quota.5h",
            numbers(&[
                ("used_percent", 54.0),
                ("resets_at_ms", to_milliseconds(resets_at) as f64),
            ]),
            now() - 2 * MINUTE,
        ),
        fact(
            "anthropic",
            "quota.7d.opus",
            numbers(&[("used_percent", 81.0)]),
            now() - 3 * MINUTE,
        ),
        fact(
            "anthropic",
            "quota.plan",
            FactValue::Text("max".to_string()),
            now() - MINUTE,
        ),
        fact(
            "anthropic",
            "agent.account",
            FactValue::Text("in use".to_string()),
            now(),
        ),
        fact(
            "openai-codex",
            "quota.5h",
            numbers(&[("used_percent", 12.0)]),
            now(),
        ),
    ];

    assert_eq!(
        accounts(&facts, "anthropic"),
        [Account {
            name: "me@example.com".to_string(),
            reported: now() - MINUTE,
            windows: vec![
                Window {
                    name: "5h".to_string(),
                    used_percent: 54.0,
                    read: now() - 2 * MINUTE,
                    resets_at: Some(resets_at),
                },
                Window {
                    name: "7d.opus".to_string(),
                    used_percent: 81.0,
                    read: now() - 3 * MINUTE,
                    resets_at: None,
                },
            ],
        }]
    );
}
