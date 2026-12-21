use crate::{Amount, Severity, Share};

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
