use super::{Shown, row};
use crate::statusbar::badge::{badge, label};
use crate::statusbar::colours::DONE;
use crate::statusbar::plain::plain;

fn shown(text: &str, value: u8) -> Shown {
    Shown {
        badge: badge(vec![label(text, DONE)]),
        value,
    }
}

#[test]
fn the_row_sets_badges_left_and_right_with_the_thread_between() {
    let left = vec![shown("A", 3), shown("B", 1)];
    let right = vec![shown("C", 2)];

    assert_eq!(plain(&row(left, right, 24)), " A   B  ──────  C ");
}
