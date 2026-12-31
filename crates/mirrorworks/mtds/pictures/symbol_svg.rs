use crate::{EmbeddedFiles, Pictures};

pub fn symbol_svg(pictures: &Pictures, name: &str) -> Option<String> {
    let cleaned = name.trim_matches(|c| c == '{' || c == '}').replace('/', "_");
    if cleaned.is_empty()
        || cleaned.contains('/')
        || cleaned.contains('\\')
        || cleaned.contains("..")
    {
        return None;
    }
    let path = pictures.mana_symbols_dir.join(format!("{cleaned}.svg"));
    EmbeddedFiles::text(&path)
}

// no test_usage necessary
