use environment::{EnvironmentFact, FactValue};

pub fn number(fact: &EnvironmentFact, piece: &str) -> Option<f64> {
    match &fact.value {
        FactValue::Pieces(pieces) => match pieces.get(piece)? {
            FactValue::Number(number) => Some(*number),
            _ => None,
        },
        _ => None,
    }
}
