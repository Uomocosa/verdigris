#[path = "__basic__/mod.rs"]
mod basic;
mod video_id;
mod video_name;

pub use basic::structs::VideoEntry;
pub use video_id::VideoId;
pub use video_name::VideoName;
