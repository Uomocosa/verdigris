use atomic_delegate_macros::atomic_delegates;

use crate::CasebookError;
use crate::listing;

pub struct YtDlp;

#[atomic_delegates]
impl YtDlp {
    pub fn list(handle: &str, limit: usize) -> Result<Vec<listing::ChannelShort>, CasebookError> {}
}

#[atomic_delegates]
impl YtDlp {
    pub(crate) fn channel_url(handle: &str) -> String {}
}

#[cfg(test)]
mod tests {
    use super::YtDlp;

    #[test]
    fn test_usage() {
        assert_eq!(
            YtDlp::channel_url("@attackoncardboard"),
            "https://www.youtube.com/@attackoncardboard/shorts"
        );
        assert_eq!(
            YtDlp::channel_url("attackoncardboard"),
            "https://www.youtube.com/@attackoncardboard/shorts"
        );
    }
}
