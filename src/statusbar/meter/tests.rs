use super::meter;

#[test]
fn a_whole_step_is_drawn_as_whole_cells_of_line() {
    assert_eq!(meter(50.0), ("━━━".to_string(), "━━━".to_string()));
}

#[test]
fn an_odd_step_ends_the_active_run_with_a_half_line() {
    assert_eq!(meter(62.0), ("━━━╸".to_string(), "━━".to_string()));
}

#[test]
fn a_reading_halfway_between_two_steps_rounds_up() {
    assert_eq!(meter(37.5), ("━━╸".to_string(), "━━━".to_string()));
}

#[test]
fn a_reading_just_above_nothing_shows_a_half_step() {
    assert_eq!(meter(1.0), ("╸".to_string(), "━━━━━".to_string()));
}

#[test]
fn a_reading_of_nothing_leaves_the_meter_empty() {
    assert_eq!(meter(0.0), (String::new(), "━━━━━━".to_string()));
}

#[test]
fn a_reading_just_below_everything_stops_half_a_step_short() {
    assert_eq!(meter(99.0), ("━━━━━╸".to_string(), String::new()));
}

#[test]
fn a_reading_of_everything_fills_the_meter() {
    assert_eq!(meter(100.0), ("━━━━━━".to_string(), String::new()));
}
