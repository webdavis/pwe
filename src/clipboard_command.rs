#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::printable::printable;
use clipboard::{ClipboardReader, Kind, kind};

const USAGE: &str = "  pwe clipboard get kind [--pasteboard <name>]
                       Print image, text or other: what the clipboard holds to paste
";

const EXAMPLES: &str = "  pwe clipboard get kind
";

pub struct ClipboardCommand<'a> {
    pub reader: &'a dyn ClipboardReader,
}

impl Command for ClipboardCommand<'_> {
    fn noun(&self) -> &'static str {
        "clipboard"
    }

    fn usage(&self) -> &'static str {
        USAGE
    }

    fn examples(&self) -> &'static str {
        EXAMPLES
    }

    fn run(&self, words: &[&str]) -> Option<Answer> {
        let pasteboard = match words {
            ["get", "kind"] => None,
            ["get", "kind", "--pasteboard", name] => Some(*name),
            _ => return None,
        };
        Some(match self.reader.held(pasteboard) {
            Ok(held) => Answer::success(format!("{}\n", word(kind(held)))),
            Err(failure) => {
                Answer::runtime_failure(format!("pwe: {}\n", printable(&failure.message)))
            }
        })
    }
}

fn word(kind: Kind) -> &'static str {
    match kind {
        Kind::Image => "image",
        Kind::Text => "text",
        Kind::Other => "other",
    }
}
