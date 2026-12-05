use std::path::Path;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use derive_more::From;

use crate::CasebookError;

#[derive(Debug, Clone, PartialEq, Eq, Deref, From)]
pub struct Vtt(pub String);

#[atomic_delegates]
impl Vtt {
    pub fn to_text(&self) -> String {}
}

#[atomic_delegates]
impl Vtt {
    pub(crate) fn from_dir(dir: &Path) -> Result<Option<Vtt>, CasebookError> {}
}

#[cfg(test)]
mod tests {
    use super::Vtt;

    #[test]
    fn test_usage() {
        let vtt = Vtt::from(String::from(
            "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\n<c>Hello</c>\n",
        ));
        assert_eq!(vtt.to_text(), "Hello\n");
    }
}
