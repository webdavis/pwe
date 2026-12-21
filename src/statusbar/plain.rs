pub fn plain(painted: &str) -> String {
    let mut text = String::new();
    let mut in_escape = false;
    for character in painted.chars() {
        match (in_escape, character) {
            (false, '\u{1b}') => in_escape = true,
            (false, _) => text.push(character),
            (true, 'm') => in_escape = false,
            (true, _) => {}
        }
    }
    text
}
