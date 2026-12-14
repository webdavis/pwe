use super::MachineMemoryFactMapper;
use crate::{EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject};
use std::collections::BTreeMap;
use std::time::SystemTime;

fn memory() -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: "machine.memory".to_string(),
    }
}

#[test]
fn map_reads_what_memory_pressure_printed_as_bytes_in_all_and_in_use() {
    let inspection =
        MachineMemoryFactMapper.map(include_str!("memory_pressure.txt"), SystemTime::UNIX_EPOCH);

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![EnvironmentFact {
                identity: memory(),
                value: FactValue::Pieces(BTreeMap::from([
                    (
                        "total_bytes".to_string(),
                        FactValue::Number(17_179_869_184.0)
                    ),
                    (
                        "used_bytes".to_string(),
                        FactValue::Number(13_107_150_848.0)
                    ),
                    (
                        "active_bytes".to_string(),
                        FactValue::Number(3_106_045_952.0)
                    ),
                    (
                        "wired_bytes".to_string(),
                        FactValue::Number(5_010_915_328.0)
                    ),
                    (
                        "compressed_bytes".to_string(),
                        FactValue::Number(4_990_189_568.0)
                    ),
                    ("free_percent".to_string(), FactValue::Number(38.0)),
                ])),
                observed: SystemTime::UNIX_EPOCH,
            }],
            failures: vec![],
        }
    );
}
