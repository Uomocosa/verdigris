#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoPay {
    Paid,
    Impossible,
    Ambiguous,
}
