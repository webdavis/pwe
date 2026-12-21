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

#[test]
fn the_row_leaves_out_the_thread_when_there_is_no_room_for_it() {
    let left = vec![shown("A", 3), shown("B", 1)];
    let right = vec![shown("C", 2)];

    assert_eq!(plain(&row(left, right, 17)), " A   B   C ");
}

#[test]
fn the_row_leaves_out_the_lowest_value_badges_whole_when_too_narrow() {
    let left = vec![shown("A", 3), shown("B", 1)];
    let right = vec![shown("C", 2)];

    assert_eq!(plain(&row(left, right, 12)), " A    C ");
}

#[test]
fn the_row_is_painted_on_the_bar_with_the_thread_in_its_colour() {
    let left = vec![shown("A", 3), shown("B", 1)];
    let right = vec![shown("C", 2)];

    let painted = row(left, right, 24);

    assert!(
        painted.starts_with("\u{1b}[48;2;25;33;48m")
            && painted.contains("\u{1b}[38;2;97;120;149m ────── ")
            && painted.ends_with("\u{1b}[0m"),
        "{painted:?}"
    );
}
