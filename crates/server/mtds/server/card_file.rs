use crate::{PageResponse, Server};

pub fn card_file(server: &Server, name: &str) -> PageResponse {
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
    let path = server.cards_dir.join(name);
    if !path.is_file() {
        return not_found;
    }
    std::fs::read(&path).map_or(not_found, |body| PageResponse {
        status: 200,
        content_type: Server::content_type_for(name),
        etag: String::new(),
        body,
        is_gzip_encoded: false,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::card_file;
    use crate::Server;

    #[test]
    fn test_usage() {
        let dir = std::env::temp_dir().join("verdigris-server-card-file-test");
        let _cleaned = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temp cards dir");
        std::fs::write(dir.join("forest.jpg"), "jpeg bytes").expect("a card picture");
        let server = Server::from_parts("s".to_owned(), PathBuf::from("page"), dir.clone());
        let found = card_file(&server, "forest.jpg");
        assert_eq!(found.status, 200);
        assert_eq!(found.body, b"jpeg bytes");
        assert_eq!(found.content_type, "image/jpeg");
        assert_eq!(card_file(&server, "../forest.jpg").status, 404);
        assert_eq!(card_file(&server, "missing.jpg").status, 404);
        let _cleaned = std::fs::remove_dir_all(&dir);
    }
}
