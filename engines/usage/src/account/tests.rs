use crate::{Account, current};
use std::time::{Duration, SystemTime};

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn account(name: &str, reported: SystemTime) -> Account {
    Account {
        name: name.to_string(),
        reported,
        windows: vec![],
    }
}

#[test]
fn the_current_account_is_the_one_last_reported() {
    let accounts = vec![
        account("me@example.com", at(200)),
        account("old@example.com", at(100)),
    ];

    assert_eq!(current(accounts), Some(account("me@example.com", at(200))));
}
