pub fn cells(text: &str) -> usize {
    text.chars().count()
}

pub fn fit<const N: usize>(texts: [&str; N], room: usize) -> [String; N] {
    let mut kept = texts.map(cells);
    while kept.iter().sum::<usize>() > room {
        let Some(longest) = (0..N).filter(|&at| kept[at] > 1).max_by_key(|&at| kept[at]) else {
            break;
        };
        kept[longest] -= 1;
    }
    std::array::from_fn(|at| cut(texts[at], kept[at]))
}

fn cut(text: &str, room: usize) -> String {
    match cells(text) > room {
        true => text
            .chars()
            .take(room.saturating_sub(1))
            .chain(['…'])
            .collect(),
        false => text.to_string(),
    }
}
