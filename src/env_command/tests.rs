use super::EnvCommand;
use crate::command::Command;
use environment::{EnvironmentFact, EnvironmentInspector, Inspection};
use std::time::SystemTime;

struct InspectorStub {
    inspection: Inspection,
}

impl EnvironmentInspector for InspectorStub {
    fn inspect(&self) -> Inspection {
        self.inspection.clone()
    }
}

fn finding(facts: Vec<EnvironmentFact>, failures: &[&str]) -> InspectorStub {
    InspectorStub {
        inspection: Inspection {
            facts,
            failures: failures.iter().map(|failure| failure.to_string()).collect(),
        },
    }
}

fn branch() -> EnvironmentFact {
    EnvironmentFact {
        key: "git.branch".to_string(),
        value: "main".to_string(),
        observed: SystemTime::UNIX_EPOCH,
    }
}

const BRANCH_JSON: &str = concat!(
    r#"{"version":1,"facts":[{"key":"git.branch","value":"main","observed_ms":0}],"#,
    r#""failures":[]}"#,
    "\n"
);

#[test]
fn list_prints_the_facts_its_inspector_found_as_one_line_of_json() {
    let inspector = finding(vec![branch()], &[]);
    let sut = EnvCommand {
        inspector: &inspector,
    };

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(answer.output, BRANCH_JSON);
    assert_eq!(answer.error, "");
    assert_eq!(answer.exit_code, 0);
}
