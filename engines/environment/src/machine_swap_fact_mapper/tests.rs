use super::MachineSwapFactMapper;
use crate::{EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject};
use std::collections::BTreeMap;
use std::time::SystemTime;

fn swap() -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: "machine.swap".to_string(),
    }
}

#[test]
fn map_reads_the_swap_sysctl_printed_as_bytes_in_all_and_in_use() {
    let inspection = MachineSwapFactMapper.map(
        "total = 7168.00M  used = 5689.44M  free = 1478.56M  (encrypted)\n",
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![EnvironmentFact {
                identity: swap(),
                value: FactValue::Pieces(BTreeMap::from([
                    (
                        "total_bytes".to_string(),
                        FactValue::Number(7_516_192_768.0)
                    ),
                    ("used_bytes".to_string(), FactValue::Number(5_965_810_237.0)),
                ])),
                observed: SystemTime::UNIX_EPOCH,
            }],
            failures: vec![],
        }
    );
}
