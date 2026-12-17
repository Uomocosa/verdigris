use std::sync::Mutex;
use std::sync::OnceLock;

pub static HOLDS_CACHE: OnceLock<Mutex<Vec<&'static str>>> = OnceLock::new();

// no test_usage necessary
