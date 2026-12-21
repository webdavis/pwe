#[cfg(test)]
mod tests;

const CELLS: usize = 6;
const LINE: &str = "━";

pub fn meter(percent: f64) -> (String, String) {
    let steps = (percent * (CELLS * 2) as f64 / 100.0).round() as usize;
    let cells = steps / 2;
    (LINE.repeat(cells), LINE.repeat(CELLS - cells))
}
