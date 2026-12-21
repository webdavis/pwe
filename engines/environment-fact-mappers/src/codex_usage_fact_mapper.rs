#[cfg(test)]
mod tests;

use environment::{
    CommandConversation, ConversationEnvironmentClient, EnvironmentFact, EnvironmentFactMapper,
    FactIdentity, FactValue, FailureKind, InspectionFailure, Subject,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

const COMMAND: &[&str] = &["codex", "app-server"];
const PROVIDER: &str = "openai-codex";
const ACCOUNT: u64 = 1;
const LIMITS: u64 = 2;
const WITHIN: Duration = Duration::from_secs(10);
const SAID: &[&str] = &[
    concat!(
        r#"{"method":"initialize","id":0,"params":{"clientInfo":{"name":"pwe","version":""#,
        env!("CARGO_PKG_VERSION"),
        r#""}}}"#
    ),
    r#"{"method":"initialized","params":{}}"#,
    r#"{"method":"account/read","id":1,"params":{"refreshToken":false}}"#,
    r#"{"method":"account/rateLimits/read","id":2}"#,
];

pub struct CodexUsageEnvironmentFactMapper;

impl CodexUsageEnvironmentFactMapper {
    pub fn with_client(
        conversation: &dyn CommandConversation,
    ) -> (ConversationEnvironmentClient<'_>, Self) {
        (
            ConversationEnvironmentClient {
                conversation,
                command: COMMAND,
                said: SAID,
                heard_enough: &heard_enough,
                within: WITHIN,
            },
            Self,
        )
    }

    pub fn reports(identity: &FactIdentity) -> bool {
        matches!(&identity.subject, Subject::Account { provider, .. } if provider == PROVIDER)
    }
}

fn heard_enough(heard: &[String]) -> bool {
    let answered: Vec<u64> = heard
        .iter()
        .filter_map(|line| id(&serde_json::from_str(line).ok()?))
        .collect();
    [ACCOUNT, LIMITS]
        .iter()
        .all(|question| answered.contains(question))
}

fn id(answer: &Value) -> Option<u64> {
    answer.get("id")?.as_u64()
}

impl EnvironmentFactMapper for CodexUsageEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        read(answer, observed)
            .unwrap_or_else(|| Err(failure(FailureKind::Unreadable, "unreadable answer")))
    }
}

fn failure(kind: FailureKind, message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind,
        message: format!("codex app-server: {message}"),
    }
}

fn read(
    answer: &str,
    observed: SystemTime,
) -> Option<Result<Vec<EnvironmentFact>, InspectionFailure>> {
    let answers: Vec<Value> = answer
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    if let Some(message) = answers
        .iter()
        .find_map(|answer| answer.pointer("/error/message")?.as_str())
    {
        return Some(Err(failure(FailureKind::Refused, message)));
    }
    let result = |question: u64| {
        answers
            .iter()
            .find(|answer| id(answer) == Some(question))?
            .get("result")
    };
    let account = result(ACCOUNT)?.get("account")?;
    if account.is_null() {
        return Some(Err(failure(FailureKind::Refused, "Codex is not logged in")));
    }
    let kind = account.get("type")?.as_str()?;
    if kind != "chatgpt" {
        return Some(Err(failure(
            FailureKind::Refused,
            &format!("Codex is logged in with {kind}, not a ChatGPT plan"),
        )));
    }
    let Some(email) = account.get("email").and_then(Value::as_str) else {
        return Some(Err(failure(
            FailureKind::Lost,
            "Codex did not say which ChatGPT account it is logged in as",
        )));
    };
    let subject = Subject::Account {
        provider: PROVIDER.to_string(),
        account: email.to_string(),
    };
    let about = |(key, value): (String, FactValue)| EnvironmentFact {
        identity: FactIdentity {
            subject: subject.clone(),
            key,
        },
        value,
        observed,
        since: None,
    };
    let plan = account
        .get("planType")
        .and_then(Value::as_str)
        .map(|plan| about(("quota.plan".to_string(), FactValue::Text(plan.to_string()))));
    let limits = result(LIMITS)?.get("rateLimits")?;
    let quotas = ["primary", "secondary"]
        .iter()
        .filter_map(|place| Some((place, limits.get(place).filter(|window| !window.is_null())?)))
        .map(|(place, window)| quota(place, window).map(about))
        .collect::<Option<Vec<_>>>()?;
    Some(Ok(plan.into_iter().chain(quotas).collect()))
}

fn quota(place: &str, window: &Value) -> Option<(String, FactValue)> {
    let mut pieces = BTreeMap::from([(
        "used_percent".to_string(),
        FactValue::Number(window.get("usedPercent")?.as_f64()?),
    )]);
    let minutes = window.get("windowDurationMins").and_then(Value::as_u64);
    if let Some(minutes) = minutes {
        pieces.insert(
            "duration_ms".to_string(),
            FactValue::Number((minutes * 60_000) as f64),
        );
    }
    if let Some(resets_at) = window.get("resetsAt").and_then(Value::as_u64) {
        pieces.insert(
            "resets_at_ms".to_string(),
            FactValue::Number((resets_at * 1_000) as f64),
        );
    }
    let name = match minutes {
        Some(minutes) if minutes >= 1_440 => format!("{}d", (minutes + 720) / 1_440),
        Some(minutes) => format!("{}h", ((minutes + 30) / 60).max(1)),
        None => place.to_string(),
    };
    Some((format!("quota.{name}"), FactValue::Pieces(pieces)))
}
