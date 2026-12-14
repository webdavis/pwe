use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum FactValue {
    Text(String),
    Number(f64),
    Pieces(BTreeMap<String, FactValue>),
}
