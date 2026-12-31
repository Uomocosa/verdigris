/// Delay before the first reconnect attempt, in milliseconds.
pub const RETRY_FIRST_MS: u64 = 1_000;

/// Delay before the second reconnect attempt, in milliseconds.
pub const RETRY_SECOND_MS: u64 = 2_000;

/// Delay before the third reconnect attempt, in milliseconds.
pub const RETRY_THIRD_MS: u64 = 4_000;

/// Delay before every later reconnect attempt, in milliseconds.
pub const RETRY_LATER_MS: u64 = 5_000;

/// How long the copy button says "Copied", in milliseconds.
pub const COPIED_LABEL_MS: u64 = 2_000;
