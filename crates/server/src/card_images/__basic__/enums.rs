#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardDownloadOutcome {
    Ready,
    NotFound,
    Failed,
    Skipped,
}
