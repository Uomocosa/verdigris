use std::path::PathBuf;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Pictures {
    pub art_jpeg: Option<Arc<Vec<u8>>>,
    pub set_symbol_svg: Option<String>,
    pub mana_symbols_dir: PathBuf,
}

#[atomic_delegates]
impl Pictures {
    #[must_use]
    pub fn symbol_svg(&self, name: &str) -> Option<String> {}

    #[must_use]
    pub fn symbol_markup(&self, name: &str, x: f32, y: f32, size: f32) -> String {}
}

#[atomic_delegates]
impl Pictures {
    pub(crate) fn hash_into(&self, hasher: &mut std::collections::hash_map::DefaultHasher) {}

    pub(crate) fn parse_view_box(header: &str) -> Option<(f32, f32, f32, f32)> {}
}

#[cfg(test)]
mod tests {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::Hasher;

    use super::Pictures;

    #[test]
    fn test_usage() {
        let dir =
            std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../ui/assets/symbols"));
        let pictures = Pictures {
            mana_symbols_dir: dir,
            ..Pictures::default()
        };
        let svg = pictures.symbol_svg("G").expect("green symbol");
        assert!(svg.contains("viewBox"));
        let markup = pictures.symbol_markup("G", 0.0, 0.0, 35.0);
        assert!(markup.contains("scale(0.35 0.35)"));
        assert!(markup.contains("<g"));
        let missing = pictures.symbol_markup("NOPE", 0.0, 0.0, 35.0);
        assert!(missing.contains("<circle"));
        let mut first = DefaultHasher::new();
        pictures.hash_into(&mut first);
        let mut second = DefaultHasher::new();
        pictures.hash_into(&mut second);
        assert_eq!(first.finish(), second.finish());
    }
}
