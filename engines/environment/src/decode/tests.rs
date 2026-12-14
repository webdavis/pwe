use super::decode_value;
use crate::{FactValue, encode_value};

#[test]
fn a_text_value_is_read_back_from_what_encode_value_wrote() {
    let value = FactValue::Text("feat/\"quoted\"\n".to_string());

    assert_eq!(decode_value(&encode_value(&value)), Ok(value));
}

#[test]
fn a_value_that_is_not_json_is_refused_with_what_was_read() {
    assert_eq!(
        decode_value("main"),
        Err("unreadable value: main".to_string())
    );
}

#[test]
fn a_value_of_a_shape_pwe_does_not_have_is_refused() {
    for raw in ["true", "null", "[1]"] {
        assert_eq!(decode_value(raw), Err(format!("unknown value: {raw}")));
    }
}
