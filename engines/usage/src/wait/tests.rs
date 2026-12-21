use crate::overdue;
use std::time::{Duration, SystemTime};

const MINUTE: Duration = Duration::from_secs(60);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

#[test]
fn a_wait_on_the_user_longer_than_half_an_hour_is_overdue() {
    let half_an_hour = now() - 30 * MINUTE;
    let longer = half_an_hour - Duration::from_secs(1);

    assert_eq!(
        (overdue(half_an_hour, now()), overdue(longer, now())),
        (false, true)
    );
}
