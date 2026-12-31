use std::sync::Arc;
use std::time::Duration;

pub type Sleeper = Arc<dyn Fn(Duration) + Send + Sync>;
