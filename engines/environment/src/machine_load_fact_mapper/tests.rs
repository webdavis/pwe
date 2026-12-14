use super::MachineLoadFactMapper;
use crate::{EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject};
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
        MachineLoadFactMapper.map("{ 6.66 10.09 24.89 }\n10\n", SystemTime::UNIX_EPOCH);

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
            }],
            failures: vec![],
        }
    );
}
