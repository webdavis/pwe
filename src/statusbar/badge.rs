#[cfg(test)]
mod tests;

use super::colours::{Colour, SECONDARY, TRACK};
use super::meter::meter;

const LEFT_CAP: &str = "";
const RIGHT_CAP: &str = "";

pub struct Run {
    text: String,
    colour: Colour,
    bold: bool,
}

pub type Field = Vec<Run>;

pub struct Badge {
    fields: Vec<Field>,
}

pub fn badge(fields: Vec<Field>) -> Badge {
    Badge { fields }
}

pub fn label(text: &str, colour: Colour) -> Field {
    vec![run(text, colour, false)]
}

pub fn figure(text: &str, colour: Colour) -> Field {
    vec![run(text, colour, true)]
}

pub fn secondary(text: &str) -> Field {
    vec![run(text, SECONDARY, false)]
}

pub fn meter_line(percent: f64, colour: Colour) -> Field {
    let (active, track) = meter(percent);
    vec![run(&active, colour, false), run(&track, TRACK, false)]
}

fn run(text: &str, colour: Colour, bold: bool) -> Run {
    Run {
        text: text.to_string(),
        colour,
        bold,
    }
}

impl Badge {
    pub fn paint(&self) -> String {
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|field| field.iter().map(|run| run.text.as_str()).collect())
            .collect();
        format!("{LEFT_CAP} {} {RIGHT_CAP}", fields.join(" "))
    }
}
