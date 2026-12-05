use std::path::Path;

use atomic_delegate_macros::atomic_delegates;

use crate::CasebookError;
use crate::fetch;
use crate::videos;

pub struct Download;

#[atomic_delegates]
impl Download {
    pub fn run(
        entry: &videos::VideoEntry,
        downloads_dir: &Path,
        max_comments: usize,
    ) -> Result<fetch::Outcome, CasebookError> {
    }
}

// no test_usage necessary
