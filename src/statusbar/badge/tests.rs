use super::{badge, figure, label, meter_line, secondary};
use crate::statusbar::colours::{DISK, FIGURE};
use crate::statusbar::plain::plain;

#[test]
fn a_badges_rounded_caps_are_its_padding_cells() {
    let disk = badge(vec![label("Disk", DISK)]);

    assert_eq!(plain(&disk.paint()), "Disk");
    assert_eq!(disk.width(), 6);
}

#[test]
fn a_badge_sets_its_fields_between_caps() {
    let disk = badge(vec![
        label("Disk", DISK),
        meter_line(62.0, DISK),
        figure("62%", DISK),
        secondary("used"),
    ]);

    assert_eq!(plain(&disk.paint()), "Disk ━━━╸━━ 62% used");
}

#[test]
fn a_badge_is_painted_in_the_quiet_pills_inks() {
    let disk = badge(vec![
        label("Disk", DISK),
        meter_line(62.0, DISK),
        figure("62%", FIGURE),
        secondary("used"),
    ]);

    assert_eq!(
        disk.paint(),
        concat!(
            "\u{1b}[48;2;25;33;48m\u{1b}[38;2;42;54;73m\u{1b}[48;2;42;54;73m",
            "\u{1b}[38;2;143;211;248mDisk ",
            "\u{1b}[38;2;143;211;248m━━━╸\u{1b}[38;2;89;108;134m━━ ",
            "\u{1b}[38;2;241;246;255m\u{1b}[1m62%\u{1b}[22m ",
            "\u{1b}[38;2;189;202;222mused",
            "\u{1b}[48;2;25;33;48m\u{1b}[38;2;42;54;73m"
        )
    );
}
