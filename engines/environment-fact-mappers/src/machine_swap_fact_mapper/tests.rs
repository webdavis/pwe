use super::MachineSwapEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject,
};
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
    let inspection = MachineSwapEnvironmentFactMapper.map(
        "total = 7168.00M  used = 5689.44M  free = 1478.56M  (encrypted)\n",
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(
        inspection,
        Ok(vec![EnvironmentFact {
            identity: swap(),
            value: FactValue::Pieces(BTreeMap::from([
                (
                    "total_bytes".to_string(),
                    FactValue::Number(7_516_192_768.0)
                ),
                ("used_bytes".to_string(), FactValue::Number(5_965_810_237.0)),
            ])),
            observed: SystemTime::UNIX_EPOCH,
            since: None,
        }])
    );
}

#[test]
fn an_answer_it_cannot_read_is_a_failure_that_names_the_swap_of_this_machine() {
    for answer in [
        "",
        "total = lots  used = 1.00M",
        "total = 1.00X  used = 1.00M",
    ] {
        let inspection = MachineSwapEnvironmentFactMapper.map(answer, SystemTime::UNIX_EPOCH);

        assert_eq!(
            MachineSwapEnvironmentFactMapper.sole_identity(),
            Some(swap())
        );
        assert_eq!(
            inspection,
            Err(InspectionFailure {
                identity: Some(swap()),
                kind: FailureKind::Unreadable,
                message: "sysctl vm.swapusage: unreadable answer".to_string(),
            }),
            "{answer}"
        );
    }
}

#[test]
fn a_swap_answer_with_nothing_after_its_total_cannot_be_read() {
    let inspection =
        MachineSwapEnvironmentFactMapper.map("used = 1.00M  total = ", SystemTime::UNIX_EPOCH);

    assert_eq!(
        inspection,
        Err(InspectionFailure {
            identity: Some(swap()),
            kind: FailureKind::Unreadable,
            message: "sysctl vm.swapusage: unreadable answer".to_string(),
        })
    );
}

#[test]
fn map_reads_swap_printed_in_kilobytes_and_in_gigabytes() {
    let inspection = MachineSwapEnvironmentFactMapper.map(
        "total = 2.00G  used = 512.00K  free = 1.50G  (encrypted)\n",
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(
        inspection.map(|facts| facts[0].value.clone()),
        Ok(FactValue::Pieces(BTreeMap::from([
            (
                "total_bytes".to_string(),
                FactValue::Number(2_147_483_648.0)
            ),
            ("used_bytes".to_string(), FactValue::Number(524_288.0)),
        ])))
    );
}
