use crate::{Amount, Load, Severity, Share};

#[test]
fn an_amounts_share_is_the_part_used_of_its_total() {
    let memory = Amount {
        used: 20.0,
        total: Some(32.0),
    };

    assert_eq!(
        memory.share(),
        Some(Share {
            percent: 62.5,
            severity: Severity::Normal,
        })
    );
}

#[test]
fn a_loads_share_is_its_one_minute_load_per_core() {
    let load = Load {
        one_minute: 2.6,
        cores: 10.0,
    };

    assert_eq!(load.share().percent, 26.0);
}

#[test]
fn a_share_of_95_percent_or_more_is_critical() {
    let disk = Amount {
        used: 960.0,
        total: Some(1_000.0),
    };

    assert_eq!(
        disk.share().map(|share| share.severity),
        Some(Severity::Critical)
    );
}

#[test]
fn an_amount_without_its_total_has_no_share() {
    let swap = Amount {
        used: 1.0,
        total: None,
    };

    assert_eq!(swap.share(), None);
}
