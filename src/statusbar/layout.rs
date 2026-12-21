#[cfg(test)]
mod tests;

use super::badge::Badge;

const THREAD: &str = "─";

pub struct Shown {
    pub badge: Badge,
    pub value: u8,
}

pub fn row(left: Vec<Shown>, right: Vec<Shown>, width: usize) -> String {
    let gap = width - side_width(&left) - side_width(&right);
    let between = match gap {
        3.. => format!(" {} ", THREAD.repeat(gap - 2)),
        _ => " ".repeat(gap),
    };
    format!("{}{between}{}", side(&left), side(&right))
}

fn side(badges: &[Shown]) -> String {
    let painted: Vec<String> = badges.iter().map(|shown| shown.badge.paint()).collect();
    painted.join(" ")
}

fn side_width(badges: &[Shown]) -> usize {
    let widths: usize = badges.iter().map(|shown| shown.badge.width()).sum();
    widths + badges.len().saturating_sub(1)
}
