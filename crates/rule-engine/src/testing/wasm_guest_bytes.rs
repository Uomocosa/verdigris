use std::path::{Path, PathBuf};

pub fn wasm_guest_bytes(guest: &str) -> Result<Vec<u8>, String> {
    let file = format!("{guest}.wasm");
    let mut tried: Vec<PathBuf> = Vec::new();
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(target_dir) = std::env::var("CARGO_TARGET_DIR")
        && !target_dir.is_empty()
    {
        candidates.push(Path::new(&target_dir).join("wasm32-unknown-unknown/plugin").join(&file));
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().take(6) {
            candidates.push(ancestor.join("wasm32-unknown-unknown/plugin").join(&file));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors().take(6) {
            candidates.push(ancestor.join("target/wasm32-unknown-unknown/plugin").join(&file));
        }
    }
    for candidate in candidates {
        if tried.contains(&candidate) {
            continue;
        }
        tried.push(candidate.clone());
        if let Ok(bytes) = std::fs::read(&candidate) {
            return Ok(bytes);
        }
    }
    Err(format!(
        "wasm guest {guest} not found (looked in {tried:?}); run `just tp <package>`: it builds the plugins with _wasm first"
    ))
}

#[cfg(test)]
mod tests {
    use super::wasm_guest_bytes;

    #[test]
    fn test_usage() {
        let bytes = wasm_guest_bytes("wasm_mill_guest").unwrap();
        assert!(
            !bytes.is_empty(),
            "the freshly built guest is read, never skipped"
        );
    }
}
