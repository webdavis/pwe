#[cfg(test)]
mod tests;

use crate::FactValue;
use serde_json::Value;

pub fn decode_value(raw: &str) -> Result<FactValue, String> {
    let json: Value = serde_json::from_str(raw).map_err(|_| format!("unreadable value: {raw}"))?;
    value(json).ok_or_else(|| format!("unknown value: {raw}"))
}

fn value(json: Value) -> Option<FactValue> {
    match json {
        Value::String(text) => Some(FactValue::Text(text)),
        Value::Number(number) => number.as_f64().map(FactValue::Number),
        Value::Object(pieces) => pieces
            .into_iter()
            .map(|(name, piece)| Some((name, value(piece)?)))
            .collect::<Option<_>>()
            .map(FactValue::Pieces),
        _ => None,
    }
}
