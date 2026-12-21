use super::MachineStorageEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind, Inspection,
    InspectionFailure, Subject,
};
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
    let inspection = MachineStorageEnvironmentFactMapper.map("Filesystem     1K-blocks      Used Available Use% Mounted on\n/dev/disk3s5   971298980 452333836 518965144  47% /System/Volumes/Data\n", SystemTime::UNIX_EPOCH);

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
                since: None,
            }],
            failures: vec![],
        }
    );
}

#[test]
fn an_answer_it_cannot_read_is_a_failure_that_names_the_storage_of_this_machine() {
    for answer in [
        "",
        "Filesystem 1K-blocks Used Available\n",
        "Filesystem 1K-blocks Used Available\n/dev/disk3s5 lots 1 2\n",
    ] {
        let inspection = MachineStorageEnvironmentFactMapper.map(answer, SystemTime::UNIX_EPOCH);

        assert_eq!(
            MachineStorageEnvironmentFactMapper.sole_identity(),
            Some(named())
        );
        assert_eq!(
            inspection.failures,
            vec![InspectionFailure {
                identity: Some(named()),
                kind: FailureKind::Unreadable,
                message: "df: unreadable answer".to_string(),
            }],
            "{answer}"
        );
    }
}
