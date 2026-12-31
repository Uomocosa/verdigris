#[path = "__basic__/mod.rs"]
mod basic;
mod card_image_downloader;
mod card_image_manifest;
mod image_fetch_error;
mod scryfall_image_source;
#[path = "__traits__/mod.rs"]
pub mod traits;

pub use basic::{CardDownloadOutcome, FetchedCardImage, PrintedCard, Sleeper};
pub use card_image_downloader::CardImageDownloader;
pub use card_image_manifest::{CardImageManifest, ManifestEntry};
pub use image_fetch_error::ImageFetchError;
pub use scryfall_image_source::ScryfallImageSource;
