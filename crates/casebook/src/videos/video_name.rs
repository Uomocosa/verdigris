use derive_more::Deref;
use serde::Deserialize;

use crate::CasebookError;

#[derive(Debug, Clone, PartialEq, Eq, Deref, Deserialize)]
#[serde(try_from = "String")]
pub struct VideoName(String);

impl TryFrom<String> for VideoName {
    type Error = CasebookError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let is_snake_case =
            name.chars().next().is_some_and(|first| first.is_ascii_lowercase() || first == '_')
                && name.chars().all(|character| {
                    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
                });
        if is_snake_case {
            Ok(Self(name))
        } else {
            Err(CasebookError::InvalidVideoName { name })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::VideoName;
    use crate::CasebookError;

    #[test]
    fn test_usage() {
        let name = VideoName::try_from(String::from("lightning_bolt")).unwrap();
        assert_eq!(*name, "lightning_bolt");
    }

    #[test]
    fn rejects_names_that_are_not_snake_case() {
        for invalid in ["Bad-Name", "9lives", "two words", "snake.case"] {
            let error = VideoName::try_from(String::from(invalid)).unwrap_err();
            assert!(matches!(error, CasebookError::InvalidVideoName { .. }));
        }
    }
}
