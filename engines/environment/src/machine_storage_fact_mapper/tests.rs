use super::MachineStorageFactMapper;
use crate::{EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject};
use std::collections::BTreeMap;
use std::time::SystemTime;

fn named() -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: "machine.storage".to_string(),
    }
}

#[test]
fn map_reads_the_volume_df_printed_as_bytes_in_all_free_and_in_use() {
    let inspection = MachineStorageFactMapper.map("Filesystem     1K-blocks      Used Available Use% Mounted on\n/dev/disk3s5   971298980 452333836 518965144  47% /System/Volumes/Data\n", SystemTime::UNIX_EPOCH);

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![EnvironmentFact {
                identity: named(),
                value: FactValue::Pieces(BTreeMap::from([
                    (
                        "total_bytes".to_string(),
                        FactValue::Number(994_610_155_520.0)
                    ),
                    (
                        "available_bytes".to_string(),
                        FactValue::Number(531_420_307_456.0)
                    ),
                    (
                        "used_bytes".to_string(),
                        FactValue::Number(463_189_848_064.0)
                    ),
                ])),
                observed: SystemTime::UNIX_EPOCH,
            }],
            failures: vec![],
        }
    );
}
