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
}

pub fn kind(held: Held) -> Kind {
    match held.image {
        true => Kind::Image,
        false => Kind::Text,
    }
}
