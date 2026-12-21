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
}

pub fn kind(_held: Held) -> Kind {
    Kind::Image
}
