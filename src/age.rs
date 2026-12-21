use std::time::SystemTime;

pub fn age(now: SystemTime, since: SystemTime) -> String {
    let seconds = now.duration_since(since).map_or(0, |age| age.as_secs());
    match seconds {
        0..60 => format!("{seconds}s"),
        60..3_600 => format!("{}m", seconds / 60),
        3_600..86_400 => format!("{}h", seconds / 3_600),
        _ => format!("{}d", seconds / 86_400),
    }
}
