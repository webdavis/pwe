use crate::unknown_reason::unknown_reason;
use agent::State;

pub fn state_detail(state: &State) -> Option<String> {
    match state {
        State::Unknown { reason } => Some(unknown_reason(reason)),
        State::Blocked {
            reason: Some(reason),
            tool: Some(tool),
        } => Some(format!("waits for {reason} of {tool}")),
        State::Blocked {
            reason: Some(reason),
            tool: None,
        } => Some(format!("waits for {reason}")),
        State::Error { message } => message.clone(),
        _ => None,
    }
}
