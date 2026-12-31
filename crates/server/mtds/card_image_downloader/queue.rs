use crate::card_images;

pub fn queue(downloader: &card_images::CardImageDownloader, name: &str) {
    let already_pending =
        downloader.pending.lock().map_or(true, |mut pending| !pending.insert(name.to_owned()));
    if already_pending {
        return;
    }
    if let Some(sender) = &downloader.sender
        && sender.send(name.to_owned()).is_err()
        && let Ok(mut pending) = downloader.pending.lock()
    {
        pending.remove(name);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::card_images;
    use crate::card_images::traits::image_source::ImageSource;

    use super::queue;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn ImageSource> =
            Arc::new(|_name: &str| Err(card_images::ImageFetchError::Unavailable));
        let downloader = card_images::CardImageDownloader::new(
            dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        );
        queue(&downloader, "Grizzly Bears");
        queue(&downloader, "Grizzly Bears");
        assert!(downloader.is_queued("Grizzly Bears"));
        assert!(!downloader.is_queued("Forest"));
        let received = downloader.receiver.lock().unwrap().as_ref().unwrap().try_recv().unwrap();
        assert_eq!(received, "Grizzly Bears");
    }
}
