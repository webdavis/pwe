use super::{badge, figure, label, meter_line, secondary};
use crate::statusbar::colours::DISK;
use crate::statusbar::plain::plain;

#[test]
fn a_badge_sets_its_fields_between_caps_with_one_cell_of_padding() {
    let disk = badge(vec![
        label("Disk", DISK),
        meter_line(62.0, DISK),
        figure("62%", DISK),
        secondary("used"),
    ]);

    assert_eq!(plain(&disk.paint()), " Disk ━━━╸━━ 62% used ");
}
