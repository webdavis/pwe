#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub image: bool,
    pub plain_text: bool,
    pub rich_text: bool,
    pub file: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Image,
    Text,
    Other,
}

pub fn kind(held: Held) -> Kind {
    match held {
        Held {
            image: true,
            rich_text: false,
            file: false,
            ..
        } => Kind::Image,
        Held {
            plain_text: true, ..
        }
        | Held {
            rich_text: true, ..
        } => Kind::Text,
        _ => Kind::Other,
    }
}
