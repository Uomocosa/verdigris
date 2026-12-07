#[path = "__basic__/mod.rs"]
mod basic;
mod error;
mod settings;

pub use basic::enums::{DownloadMode, SettingsLoad};
pub use basic::structs::ImageSettings;
pub use error::Error;
pub use settings::Settings;
