#[cfg(test)]
mod tests;

use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject, from_milliseconds,
};
use serde_json::Value;
use std::collections::BTreeMap;

const COMMAND: &[&str] = &["omp", "usage", "--json"];

pub struct OmpUsageEnvironmentFactMapper;

impl OmpUsageEnvironmentFactMapper {
    pub fn with_client(runner: &dyn CommandRunner) -> (CommandEnvironmentClient<'_>, Self) {
        (
            CommandEnvironmentClient {
                runner,
                command: COMMAND,
            },
            Self,
        )
    }

    pub fn map(&self, answer: &str) -> (Vec<EnvironmentFact>, Vec<InspectionFailure>) {
        read(answer).unwrap_or_else(|| {
            (
                vec![],
                vec![failure(FailureKind::Unreadable, "unreadable answer")],
            )
        })
    }
}

fn failure(kind: FailureKind, message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind,
        message: format!("omp usage --json: {message}"),
    }
}

fn read(answer: &str) -> Option<(Vec<EnvironmentFact>, Vec<InspectionFailure>)> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let mut facts = vec![];
    let mut failures = vec![];
    for report in answer.get("reports")?.as_array()? {
        match report_facts(report)? {
            Ok(more) => facts.extend(more),
            Err(failure) => failures.push(failure),
        }
    }
    let without_usage = listed(&answer, "accountsWithoutUsage").map(|account| {
        let rejected = account
            .get("usageAuthRejected")
            .and_then(Value::as_u64)
            .map(|status| format!(": usage auth rejected ({status})"))
            .unwrap_or_default();
        Some(failure(
            FailureKind::Unavailable,
            &format!("no usage for {}{rejected}", named(account)?),
        ))
    });
    let disabled = listed(&answer, "disabledCredentials").map(|account| {
        Some(failure(
            FailureKind::Refused,
            &format!(
                "{} is disabled: {}",
                named(account)?,
                account.get("cause")?.as_str()?
            ),
        ))
    });
    let rejected = listed(&answer, "orgPolicyRejectedAccounts").map(|account| {
        Some(failure(
            FailureKind::Refused,
            &format!("{}: {}", named(account)?, account.get("status")?.as_str()?),
        ))
    });
    failures.extend(
        without_usage
            .chain(disabled)
            .chain(rejected)
            .collect::<Option<Vec<_>>>()?,
    );
    Some((facts, failures))
}

fn listed<'a>(answer: &'a Value, list: &str) -> impl Iterator<Item = &'a Value> {
    answer
        .get(list)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn named(account: &Value) -> Option<String> {
    let provider = account.get("provider")?.as_str()?;
    Some(
        match ["email", "accountId"]
            .iter()
            .find_map(|name| account.get(name)?.as_str())
        {
            Some(name) => format!("the {provider} account {name}"),
            None => format!("an unnamed {provider} account"),
        },
    )
}

fn report_facts(report: &Value) -> Option<Result<Vec<EnvironmentFact>, InspectionFailure>> {
    let provider = report.get("provider")?.as_str()?;
    let account = match report.pointer("/metadata/email").and_then(Value::as_str) {
        Some(email) => email.to_string(),
        None => match report
            .pointer("/metadata/credentialId")
            .and_then(Value::as_u64)
        {
            Some(credential) => format!("credential {credential}"),
            None => {
                return Some(Err(failure(
                    FailureKind::Lost,
                    &format!("the usage of an unnamed {provider} account cannot be saved"),
                )));
            }
        },
    };
    let subject = Subject::Account {
        provider: provider.to_string(),
        account,
    };
    let observed = from_milliseconds(report.get("fetchedAt")?.as_u64()?);
    let about = |key: String, value: FactValue| EnvironmentFact {
        identity: FactIdentity {
            subject: subject.clone(),
            key,
        },
        value,
        observed,
        since: None,
    };
    let plan = ["subscriptionPlan", "planType"]
        .iter()
        .find_map(|name| report["metadata"].get(name)?.as_str())
        .map(|plan| about("quota.plan".to_string(), FactValue::Text(plan.to_string())));
    let quotas: Vec<EnvironmentFact> = report
        .get("limits")?
        .as_array()?
        .iter()
        .filter_map(|limit| {
            let fraction = limit.pointer("/amount/usedFraction")?.as_f64()?;
            let window = limit.pointer("/window/id")?.as_str()?;
            let key = match limit.pointer("/scope/tier").and_then(Value::as_str) {
                Some(tier) => format!("quota.{window}.{tier}"),
                None => format!("quota.{window}"),
            };
            let mut pieces = BTreeMap::from([(
                "used_percent".to_string(),
                FactValue::Number((fraction * 1e8).round() / 1e6),
            )]);
            for (name, omp_name) in [("duration_ms", "durationMs"), ("resets_at_ms", "resetsAt")] {
                if let Some(number) = limit["window"].get(omp_name).and_then(Value::as_f64) {
                    pieces.insert(name.to_string(), FactValue::Number(number));
                }
            }
            Some(about(key, FactValue::Pieces(pieces)))
        })
        .collect();
    Some(Ok(plan.into_iter().chain(quotas).collect()))
}
