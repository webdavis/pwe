use super::{Event, session_events};
use environment::{EnvironmentFact, FactValue};
use std::collections::HashMap;

#[derive(Default)]
pub struct OpenWaits {
    open: HashMap<(String, String), Vec<FactValue>>,
}

impl OpenWaits {
    pub fn follow(&mut self, event: &Event) -> Vec<EnvironmentFact> {
        match event.text("event") {
            Some("user_wait_start") => {
                self.of(event).push(session_events::wait(event).value);
                Vec::new()
            }
            Some("user_wait_end") => {
                let ended = session_events::wait(event).value;
                let open = self.of(event);
                let shown = open.last() == Some(&ended);
                open.retain(|wait| *wait != ended);
                match open.last() {
                    None => vec![session_events::state(event, "working")],
                    Some(wait) if shown => vec![event.fact("agent.wait", wait.clone())],
                    Some(_) => Vec::new(),
                }
            }
            Some("agent_end") => {
                self.of(event).clear();
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn of(&mut self, event: &Event) -> &mut Vec<FactValue> {
        self.open
            .entry((event.harness.clone(), event.session.clone()))
            .or_default()
    }
}
