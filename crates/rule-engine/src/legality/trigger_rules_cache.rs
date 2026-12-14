use std::sync::Mutex;
use std::sync::OnceLock;

use crate::legality;

pub static TRIGGER_RULES_CACHE: OnceLock<Mutex<legality::TriggerRulesMap>> = OnceLock::new();

// no test_usage necessary
