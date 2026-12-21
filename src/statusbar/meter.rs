#[cfg(test)]
mod tests;

const CELLS: usize = 6;
const LINE: &str = "━";
const HALF_LINE: &str = "╸";

pub fn meter(percent: f64) -> (String, String) {
    let steps = match percent {
        ..=0.0 => 0,
        100.0.. => CELLS * 2,
        _ => ((percent * (CELLS * 2) as f64 / 100.0).round() as usize).clamp(1, CELLS * 2 - 1),
    };
    let half = if steps % 2 == 1 { HALF_LINE } else { "" };
    (
        LINE.repeat(steps / 2) + half,
        LINE.repeat(CELLS - steps.div_ceil(2)),
    )
}
