use crate::machine;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};
use usage::{Amount, Load, Machine};

fn reading(key: &str, pieces: &[(&str, f64)]) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Pieces(
            pieces
                .iter()
                .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
                .collect(),
        ),
        observed: SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500),
        since: None,
    }
}

#[test]
fn the_machines_readings_are_its_memory_swap_storage_and_load() {
    let facts = [
        reading(
            "machine.memory",
            &[("total_bytes", 32.0), ("used_bytes", 20.0)],
        ),
        reading("machine.swap", &[("total_bytes", 2.0), ("used_bytes", 1.0)]),
        reading(
            "machine.storage",
            &[
                ("total_bytes", 1_000.0),
                ("available_bytes", 380.0),
                ("used_bytes", 620.0),
            ],
        ),
        reading(
            "machine.load",
            &[("one_minute", 2.6), ("five_minutes", 1.0), ("cores", 10.0)],
        ),
    ];

    assert_eq!(
        machine(&facts),
        Machine {
            memory: Some(Amount {
                used: 20.0,
                total: Some(32.0),
            }),
            swap: Some(Amount {
                used: 1.0,
                total: Some(2.0),
            }),
            storage: Some(Amount {
                used: 620.0,
                total: Some(1_000.0),
            }),
            load: Some(Load {
                one_minute: 2.6,
                cores: 10.0,
            }),
        }
    );
}

#[test]
fn a_reading_without_its_total_still_says_what_is_used() {
    let facts = [reading("machine.swap", &[("used_bytes", 1.0)])];

    assert_eq!(
        machine(&facts).swap,
        Some(Amount {
            used: 1.0,
            total: None,
        })
    );
}
