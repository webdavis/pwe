#[cfg(test)]
mod tests;

use crate::FactValue;
use serde_json::Value;

pub fn decode_value(raw: &str) -> Result<FactValue, String> {
    match serde_json::from_str(raw) {
        Ok(Value::String(text)) => Ok(FactValue::Text(text)),
        Ok(_) => Err(format!("unknown value: {raw}")),
        Err(_) => Err(format!("unreadable value: {raw}")),
    }
}
