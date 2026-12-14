use super::CompositeEnvironmentInspector;
use crate::{EnvironmentFact, EnvironmentInspector, Inspection};
use std::time::SystemTime;

struct InspectorStub {
    inspection: Inspection,
}

impl EnvironmentInspector for InspectorStub {
    fn inspect(&self) -> Inspection {
        self.inspection.clone()
    }
}

fn fact(key: &str) -> EnvironmentFact {
    EnvironmentFact {
        key: key.to_string(),
        value: "value".to_string(),
        observed: SystemTime::UNIX_EPOCH,
    }
}

fn finding(keys: &[&str]) -> InspectorStub {
    InspectorStub {
        inspection: Inspection {
            facts: keys.iter().map(|key| fact(key)).collect(),
            failures: vec![],
        },
    }
}

#[test]
fn inspect_returns_the_facts_of_every_inspector_in_order() {
    let first = finding(&["a", "b"]);
    let second = finding(&["c"]);
    let sut = CompositeEnvironmentInspector {
        inspectors: &[&first, &second],
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![fact("a"), fact("b"), fact("c")]);
}
