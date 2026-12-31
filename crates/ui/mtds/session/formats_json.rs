use serde_json::{Value, json};
use verdigris_server::GameFormat;

use crate::Session;

const FORMATS: [(GameFormat, &str, &str); 2] = [
    (GameFormat::OneVsOne, "1v1", "60 cards, 20 life"),
    (
        GameFormat::CommanderOneVsOne,
        "Commander 1v1",
        "100 cards, 40 life",
    ),
];

pub fn formats_json(session: &Session) -> Vec<Value> {
    FORMATS
        .iter()
        .map(|(format, label, sub)| {
            json!({
                "id": label,
                "label": label,
                "sub": sub,
                "selected": *format == session.format,
            })
        })
        .collect()
}

// no test_usage necessary
