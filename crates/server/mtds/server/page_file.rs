use crate::{PageResponse, Server};

pub fn page_file(
    server: &Server,
    name: &str,
    does_accept_gzip: bool,
    if_none_match: Option<&str>,
) -> PageResponse {
    let not_found = PageResponse {
        status: 404,
        content_type: "text/plain; charset=utf-8".to_owned(),
        etag: String::new(),
        body: Vec::new(),
        is_gzip_encoded: false,
    };
    let is_rejected = name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.starts_with('.');
    if is_rejected {
        return not_found;
    }
    let gz_path = server.page_dir.join(format!("{name}.gz"));
    let plain_path = server.page_dir.join(name);
    let (path, is_gzip_encoded) = if does_accept_gzip && gz_path.is_file() {
        (gz_path, true)
    } else {
        (plain_path, false)
    };
    let Ok(metadata) = std::fs::metadata(&path) else {
        return not_found;
    };
    let modified_nanos = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_nanos());
    let etag = format!("\"{}-{modified_nanos}\"", metadata.len());
    let content_type = Server::content_type_for(name);
    if if_none_match == Some(etag.as_str()) {
        return PageResponse {
            status: 304,
            content_type,
            etag,
            body: Vec::new(),
            is_gzip_encoded,
        };
    }
    std::fs::read(&path).map_or(not_found, |body| PageResponse {
        status: 200,
        content_type,
        etag,
        body,
        is_gzip_encoded,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::page_file;
    use crate::Server;

    #[test]
    fn test_usage() {
        let dir = std::env::temp_dir().join("verdigris-server-page-file-test");
        let _cleaned = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temp page dir");
        std::fs::write(dir.join("index.html"), "<html>verdigris</html>").expect("index");
        std::fs::write(dir.join("index.html.gz"), "gzipped").expect("index gz");
        let server = Server::from_parts("s".to_owned(), dir.clone(), PathBuf::from("cards"));
        let plain = page_file(&server, "index.html", false, None);
        assert_eq!(plain.status, 200);
        assert_eq!(plain.body, b"<html>verdigris</html>");
        assert!(!plain.is_gzip_encoded);
        let gzipped = page_file(&server, "index.html", true, None);
        assert!(gzipped.is_gzip_encoded);
        assert_eq!(gzipped.body, b"gzipped");
        let revalidated = page_file(&server, "index.html", true, Some(&gzipped.etag));
        assert_eq!(revalidated.status, 304);
        assert_eq!(revalidated.body.len(), 0);
        assert_eq!(page_file(&server, "../secret", false, None).status, 404);
        assert_eq!(page_file(&server, "missing.js", false, None).status, 404);
        let _cleaned = std::fs::remove_dir_all(&dir);
    }
}
