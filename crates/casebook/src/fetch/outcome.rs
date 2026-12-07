use std::fmt::Display;
use std::fmt::Formatter;

use crate::CasebookError;
use crate::videos;

#[derive(Debug)]
pub enum Outcome {
    Fetched {
        name: videos::VideoName,
    },
    NoTranscript {
        name: videos::VideoName,
    },
    Skipped {
        name: videos::VideoName,
    },
    Failed {
        name: videos::VideoName,
        source: CasebookError,
    },
}

impl Display for Outcome {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fetched { name } => write!(formatter, "[FETCHED] {}", name.as_str()),
            Self::NoTranscript { name } => write!(formatter, "[NO TRANSCRIPT] {}", name.as_str()),
            Self::Skipped { name } => {
                write!(formatter, "[SKIPPED] {} (already fetched)", name.as_str())
            }
            Self::Failed { name, source } => {
                write!(formatter, "[FAILED] {}: {source}", name.as_str())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Outcome;
    use crate::CasebookError;
    use crate::videos;

    #[test]
    fn test_usage() {
        let name = videos::VideoName::try_from(String::from("probe_buysingles")).unwrap();
        assert_eq!(
            Outcome::Fetched { name: name.clone() }.to_string(),
            "[FETCHED] probe_buysingles"
        );
        assert_eq!(
            Outcome::NoTranscript { name: name.clone() }.to_string(),
            "[NO TRANSCRIPT] probe_buysingles"
        );
        assert_eq!(
            Outcome::Skipped { name: name.clone() }.to_string(),
            "[SKIPPED] probe_buysingles (already fetched)"
        );
        let failed = Outcome::Failed {
            name,
            source: CasebookError::UnknownVideo {
                name: String::from("probe_buysingles"),
            },
        };
        assert_eq!(
            failed.to_string(),
            "[FAILED] probe_buysingles: no such video `probe_buysingles` in videos.toml"
        );
    }
}
