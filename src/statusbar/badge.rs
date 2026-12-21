#[cfg(test)]
mod tests;

use super::colours::{BAR, Colour, FIGURE, SECONDARY, SURFACE, TRACK, UNAVAILABLE};
use super::marks::usage_mark;
use super::meter::meter;
use usage::Severity;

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

pub fn muted(text: &str) -> Field {
    vec![run(text, UNAVAILABLE, false)]
}

pub fn meter_line(percent: f64, colour: Colour) -> Field {
    let (active, track) = meter(percent);
    vec![run(&active, colour, false), run(&track, TRACK, false)]
}

pub fn usage(percent: f64, severity: Severity, colour: Colour) -> Vec<Field> {
    let mark = usage_mark(severity);
    vec![
        meter_line(percent, mark.map_or(colour, |mark| mark.colour)),
        figure(
            &format!("{}%{}", percent.round(), mark.map_or("", |mark| mark.sign)),
            mark.map_or(FIGURE, |mark| mark.colour),
        ),
    ]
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
            .map(|field| field.iter().map(Run::paint).collect())
            .collect();
        let cap = format!("{}{}", background(BAR), foreground(SURFACE));
        format!(
            "{cap}{LEFT_CAP}{}{}{cap}{RIGHT_CAP}",
            background(SURFACE),
            fields.join(" ")
        )
    }

    pub fn width(&self) -> usize {
        let text: usize = self
            .fields
            .iter()
            .flatten()
            .map(|run| run.text.chars().count())
            .sum();
        text + self.fields.len().saturating_sub(1) + 2
    }
}

impl Run {
    fn paint(&self) -> String {
        let ink = foreground(self.colour);
        match self.bold {
            true => format!("{ink}\u{1b}[1m{}\u{1b}[22m", self.text),
            false => format!("{ink}{}", self.text),
        }
    }
}

pub fn foreground(Colour(red, green, blue): Colour) -> String {
    format!("\u{1b}[38;2;{red};{green};{blue}m")
}

pub fn background(Colour(red, green, blue): Colour) -> String {
    format!("\u{1b}[48;2;{red};{green};{blue}m")
}
