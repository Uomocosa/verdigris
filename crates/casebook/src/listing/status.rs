use std::fmt::Display;
use std::fmt::Formatter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    New,
    Listed,
    Implemented,
    Discarded { reason: Option<String> },
}

impl Display for Status {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::New => write!(formatter, "[NEW]"),
            Self::Listed => write!(formatter, "[LISTED]"),
            Self::Implemented => write!(formatter, "[IMPLEMENTED]"),
            Self::Discarded { .. } => write!(formatter, "[DISCARDED]"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Status;

    #[test]
    fn test_usage() {
        assert_eq!(Status::New.to_string(), "[NEW]");
        assert_eq!(Status::Listed.to_string(), "[LISTED]");
        assert_eq!(Status::Implemented.to_string(), "[IMPLEMENTED]");
        assert_eq!(
            Status::Discarded {
                reason: Some(String::from("not an MTG case"))
            }
            .to_string(),
            "[DISCARDED]"
        );
    }
}
