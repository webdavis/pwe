pub fn cells(text: &str) -> usize {
    text.chars().count()
}

pub fn cut(text: &str, room: usize) -> String {
    match cells(text) > room {
        true => text
            .chars()
            .take(room.saturating_sub(1))
            .chain(['…'])
            .collect(),
        false => text.to_string(),
    }
}
