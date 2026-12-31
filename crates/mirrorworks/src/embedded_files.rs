use std::path::Path;

use atomic_delegate_macros::atomic_delegates;

#[cfg(target_family = "wasm")]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/embedded_files.rs"));
}

pub struct EmbeddedFiles;

#[rustfmt::skip]
impl EmbeddedFiles {
    #[must_use]
    pub fn text(path: &Path) -> Option<String> { String::from_utf8(Self::read(path)?).ok() }
}

#[atomic_delegates]
impl EmbeddedFiles {
    pub fn read(path: &Path) -> Option<Vec<u8>> {}

    pub fn exists(path: &Path) -> bool {}
}

impl EmbeddedFiles {
    #[cfg(target_family = "wasm")]
    pub(crate) fn embedded(path: &Path) -> Option<&'static [u8]> {
        let text = path.to_str()?;
        let (_, name) = text.rsplit_once("/assets/")?;
        generated::FILES.iter().find(|(file, _)| *file == name).map(|(_, bytes)| *bytes)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::EmbeddedFiles;

    #[test]
    fn test_usage() {
        let green = PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ui/assets/symbols/G.svg"
        ));
        let text = EmbeddedFiles::text(&green).unwrap();
        assert!(text.contains("viewBox"));
        assert!(EmbeddedFiles::exists(&green));
        assert!(!EmbeddedFiles::exists(&green.with_extension("missing")));
        assert_eq!(EmbeddedFiles::read(&green.with_extension("missing")), None);
    }
}
