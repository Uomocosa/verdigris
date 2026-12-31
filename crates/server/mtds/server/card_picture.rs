use crate::{CardImageManifest, PageResponse, Server};

pub fn card_picture(server: &Server, name: &str) -> PageResponse {
    let not_found = PageResponse {
        status: 404,
        content_type: "text/plain; charset=utf-8".to_owned(),
        etag: String::new(),
        body: Vec::new(),
        is_gzip_encoded: false,
    };
    if !Server::is_known_card(name) {
        return not_found;
    }
    let manifest = CardImageManifest::from(server.cards_dir.as_path());
    if let Some(id) = manifest.id_for(name) {
        let path = server.cards_dir.join(&id).join("art_crop.jpg");
        if path.is_file()
            && let Ok(body) = std::fs::read(&path)
        {
            return PageResponse {
                status: 200,
                content_type: "image/jpeg".to_owned(),
                etag: String::new(),
                body,
                is_gzip_encoded: false,
            };
        }
    }
    if manifest.is_negative(name, Server::now_secs()) {
        return not_found;
    }
    server.card_images.queue(name);
    PageResponse {
        status: 202,
        content_type: "text/plain; charset=utf-8".to_owned(),
        etag: String::new(),
        body: Vec::new(),
        is_gzip_encoded: false,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use crate::card_images;
    use crate::{CardImageDownloader, CardImageManifest, FetchedCardImage, Server};

    use super::card_picture;

    #[test]
    fn test_usage() {
        let dir = std::env::temp_dir().join("verdigris-server-card-picture-test");
        let _cleaned = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temp cards dir");
        let image_dir = dir.join("bears-id");
        std::fs::create_dir_all(&image_dir).expect("an image dir");
        std::fs::write(image_dir.join("art_crop.jpg"), b"jpeg bytes").expect("a card picture");
        let mut manifest = CardImageManifest::default();
        manifest.record_fetch(
            "Grizzly Bears",
            &FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: None,
                printed: None,
                art_crop: Vec::new(),
            },
            0,
        );
        manifest.save(&dir);
        let downloader = Arc::new(CardImageDownloader::from(dir.clone()));
        let server = Server::from_parts_with_card_images(
            "s".to_owned(),
            PathBuf::from("page"),
            dir.clone(),
            downloader,
        );
        let found = card_picture(&server, "Grizzly Bears");
        assert_eq!(found.status, 200);
        assert_eq!(found.body, b"jpeg bytes");
        assert_eq!(found.content_type, "image/jpeg");
        assert_eq!(card_picture(&server, "Not A Real Card").status, 404);
        let _cleaned = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_known_card_is_queued_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn card_images::traits::image_source::ImageSource> =
            Arc::new(|_name: &str| Err(card_images::ImageFetchError::Unavailable));
        let downloader = Arc::new(CardImageDownloader::new(
            dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        ));
        let server = Server::from_parts_with_card_images(
            "s".to_owned(),
            PathBuf::from("page"),
            dir.path().to_path_buf(),
            downloader,
        );
        let missing = card_picture(&server, "Grizzly Bears");
        assert_eq!(missing.status, 202);
        assert_eq!(card_picture(&server, "Not A Real Card").status, 404);
    }
}
