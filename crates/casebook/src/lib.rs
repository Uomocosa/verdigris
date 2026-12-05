mod casebook_error;
pub mod fetch;
pub mod listing;
#[path = "../mtds/mod.rs"]
mod mtds;
pub mod videos;
mod videos_file;

pub use casebook_error::CasebookError;
pub use videos_file::VideosFile;
