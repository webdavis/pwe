use std::time::{Duration, SystemTime};

pub fn age(now: SystemTime, since: SystemTime) -> String {
    lasted(now.duration_since(since).unwrap_or_default())
}

pub fn lasted(time: Duration) -> String {
    let seconds = time.as_secs();
    match seconds {
        0..60 => format!("{seconds}s"),
        60..3_600 => format!("{}m", seconds / 60),
        3_600..86_400 => format!("{}h", seconds / 3_600),
        _ => format!("{}d", seconds / 86_400),
    }
}
