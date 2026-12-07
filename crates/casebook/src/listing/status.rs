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
        let label = match self {
            Self::New => "[NEW]",
            Self::Listed => "[LISTED]",
            Self::Implemented => "[IMPLEMENTED]",
            Self::Discarded { .. } => "[DISCARDED]",
        };
        formatter.pad(label)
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
        assert_eq!(format!("{:<13}", Status::New), format!("{:<13}", "[NEW]"));
        assert_eq!(
            format!("{:<13}", Status::Listed),
            format!("{:<13}", "[LISTED]")
        );
        assert_eq!(
            format!("{:<13}", Status::Implemented),
            format!("{:<13}", "[IMPLEMENTED]")
        );
        assert_eq!(
            format!("{:<13}", Status::Discarded { reason: None }),
            format!("{:<13}", "[DISCARDED]")
        );
    }
}
