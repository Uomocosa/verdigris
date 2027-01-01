use crate::Server;

pub fn queue_card_images(server: &Server, names: &[String]) {
    for name in names {
        if Server::is_known_card(name) {
            server.card_images.queue(name);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex, mpsc};

    use crate::card_images;
    use crate::{CardImageDownloader, Server};

    use super::queue_card_images;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let (checked, wait_for_check) = mpsc::channel::<()>();
        let wait_for_check = Mutex::new(wait_for_check);
        let source: Arc<dyn card_images::traits::image_source::ImageSource> =
            Arc::new(move |_name: &str| {
                let _ = wait_for_check.lock().unwrap().recv();
                Err(card_images::ImageFetchError::Unavailable)
            });
        let downloader = Arc::new(CardImageDownloader::new(
            dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        ));
        let server = Server::from_parts_with_card_images(
            "s".to_owned(),
            PathBuf::from("page"),
            dir.path().to_path_buf(),
            Arc::clone(&downloader),
        );
        queue_card_images(
            &server,
            &["Grizzly Bears".to_owned(), "Not A Real Card".to_owned()],
        );
        assert!(server.card_images.is_queued("Grizzly Bears"));
        assert!(!server.card_images.is_queued("Not A Real Card"));
        drop(checked);
    }
}
