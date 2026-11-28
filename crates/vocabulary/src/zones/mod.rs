#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::components::{InZone, LeftZone, ZoneContents};
pub use basic::enums::SharedZone;

mod zone;
pub use zone::Zone;
