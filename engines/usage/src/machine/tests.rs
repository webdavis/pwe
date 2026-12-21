use crate::{Amount, Load, Severity, Share};

#[test]
fn an_amounts_share_is_the_part_used_of_its_total() {
    let memory = Amount {
        used: 20.0,
        total: 32.0,
    };

    assert_eq!(
        memory.share(),
        Share {
            percent: 62.5,
            severity: Severity::Normal,
        }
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
