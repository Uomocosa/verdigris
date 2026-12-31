use std::path::{Path, PathBuf};
use std::sync::Arc;

use mirrorworks::EmbeddedFiles;

pub fn art_jpeg(path: &Path) -> Option<Arc<Vec<u8>>> {
    use std::cell::RefCell;
    use std::collections::HashMap;

    thread_local! {
        static ART_CACHE: RefCell<HashMap<PathBuf, Arc<Vec<u8>>>> =
            RefCell::new(HashMap::new());
    }
    if let Some(cached) = ART_CACHE.with(|cache| cache.borrow().get(path).cloned()) {
        return Some(cached);
    }
    let bytes = Arc::new(EmbeddedFiles::read(path)?);
    ART_CACHE.with(|cache| {
        let _ = cache.borrow_mut().insert(path.to_path_buf(), Arc::clone(&bytes));
    });
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use super::art_jpeg;

    #[test]
    fn test_usage() {
        let path = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/cards/grizzly_bears__art_crop.jpg"
        ));
        let first = art_jpeg(path).expect("art");
        let second = art_jpeg(path).expect("art again");
        assert!(Arc::ptr_eq(&first, &second));
        assert!(art_jpeg(Path::new("/nonexistent/card.jpg")).is_none());
    }
}
