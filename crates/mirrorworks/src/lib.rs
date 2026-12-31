extern crate self as mirrorworks;

#[path = "__basic__/mod.rs"]
mod basic;
pub(crate) mod battlefield;
mod card_face;
mod constants;
mod embedded_files;
pub(crate) mod full;
mod pictures;
mod shape;
pub(crate) mod text_box;

#[path = "../mtds/mod.rs"]
mod mtds;

pub use basic::badge::Badge;
pub use basic::change::Change;
pub use basic::counter::Counter;
pub use basic::credits::Credits;
pub use basic::frame::Frame;
pub use basic::text_line::TextLine;
pub use card_face::CardFace;
pub use embedded_files::EmbeddedFiles;
pub use pictures::Pictures;
pub use shape::Shape;

#[cfg(test)]
mod tests {
    use crate::Shape;

    #[test]
    fn test_usage() {
        assert_eq!(Shape::Battlefield.units(), (140.0, 110.0));
        assert_eq!(Shape::Full.units(), (744.0, 1040.0));
    }
}
