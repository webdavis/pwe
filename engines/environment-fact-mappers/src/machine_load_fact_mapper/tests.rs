use super::MachineLoadEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind, Inspection,
    InspectionFailure, Subject,
};
use std::collections::BTreeMap;
use std::time::SystemTime;

fn named() -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: "machine.load".to_string(),
    }
}

#[test]
fn map_reads_the_load_averages_and_the_cores_sysctl_printed() {
    let inspection =
        MachineLoadEnvironmentFactMapper.map("{ 6.66 10.09 24.89 }\n10\n", SystemTime::UNIX_EPOCH);

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![EnvironmentFact {
                identity: named(),
                value: FactValue::Pieces(BTreeMap::from([
                    ("one_minute".to_string(), FactValue::Number(6.66)),
                    ("five_minutes".to_string(), FactValue::Number(10.09)),
                    ("fifteen_minutes".to_string(), FactValue::Number(24.89)),
                    ("cores".to_string(), FactValue::Number(10.0)),
                ])),
                observed: SystemTime::UNIX_EPOCH,
                since: None,
            }],
            failures: vec![],
        }
    );
}

#[test]
fn an_answer_it_cannot_read_is_a_failure_that_names_the_load_of_this_machine() {
    for answer in ["", "{ 1.0 2.0 }\n10\n", "{ 1.0 2.0 3.0 }\n"] {
        let inspection = MachineLoadEnvironmentFactMapper.map(answer, SystemTime::UNIX_EPOCH);

        assert_eq!(
            MachineLoadEnvironmentFactMapper.sole_identity(),
            Some(named())
        );
        assert_eq!(
            inspection.failures,
            vec![InspectionFailure {
                identity: Some(named()),
                kind: FailureKind::Unreadable,
                message: "sysctl vm.loadavg: unreadable answer".to_string(),
            }],
            "{answer}"
        );
    }
}
