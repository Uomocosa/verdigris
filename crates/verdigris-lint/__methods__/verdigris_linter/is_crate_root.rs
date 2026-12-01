use std::path::Path;

pub fn is_crate_root(root: &Path, absolute: &Path, name: &Path) -> bool {
    let candidate = root.join(name);
    let (Ok(candidate), Ok(absolute)) = (candidate.canonicalize(), absolute.canonicalize()) else {
        return false;
    };
    candidate == absolute
}

#[cfg(test)]
mod tests {
    use super::is_crate_root;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        assert!(is_crate_root(
            dir.path(),
            &nested,
            std::path::Path::new("nested")
        ));
    }

    #[test]
    fn nested_dir_is_not_a_crate_root() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("outer").join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        assert!(!is_crate_root(
            dir.path(),
            &nested,
            std::path::Path::new("nested")
        ));
    }

    #[test]
    fn missing_absolute_path_is_outside() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("no-such-dir");
        assert!(!is_crate_root(
            dir.path(),
            &missing,
            std::path::Path::new("no-such-dir")
        ));
    }
}
