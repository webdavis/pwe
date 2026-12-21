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
        match read(answer) {
            Some(facts) => (facts, vec![]),
            None => (
                vec![],
                vec![InspectionFailure {
                    identity: None,
                    kind: FailureKind::Unreadable,
                    message: "omp usage --json: unreadable answer".to_string(),
                }],
            ),
        }
    }
}

fn read(answer: &str) -> Option<Vec<EnvironmentFact>> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let reports: Vec<Vec<EnvironmentFact>> = answer
        .get("reports")?
        .as_array()?
        .iter()
        .map(report)
        .collect::<Option<_>>()?;
    Some(reports.concat())
}

fn report(report: &Value) -> Option<Vec<EnvironmentFact>> {
    let subject = Subject::Account {
        provider: report.get("provider")?.as_str()?.to_string(),
        account: match report.pointer("/metadata/email").and_then(Value::as_str) {
            Some(email) => email.to_string(),
            None => format!(
                "credential {}",
                report.pointer("/metadata/credentialId")?.as_u64()?
            ),
        },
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
    Some(plan.into_iter().chain(quotas).collect())
}
