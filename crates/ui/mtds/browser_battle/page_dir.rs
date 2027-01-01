#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
pub fn page_dir() -> Option<PathBuf> {
    if let Ok(chosen) = std::env::var("BROWSER_BATTLE_PAGE_DIR") {
        let path = PathBuf::from(chosen);
        if path.join("index.html").exists() {
            return Some(path);
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(target) = std::env::var("CARGO_TARGET_DIR") {
        candidates.push(PathBuf::from(target).join("release/page"));
    }
    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        candidates.push(PathBuf::from(manifest).join("../../target/release/page"));
    }
    candidates.push(PathBuf::from("target/release/page"));
    candidates.into_iter().find(|path| path.join("index.html").exists())
}

// no test_usage necessary
