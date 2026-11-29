#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("card {card}: cannot parse {field} from {text:?}")]
    Header {
        card: String,
        field: &'static str,
        text: String,
    },
    #[error("card {card}: unparsed text at offset {offset}: {line:?}")]
    Unparsed {
        card: String,
        line: String,
        offset: usize,
    },
}
