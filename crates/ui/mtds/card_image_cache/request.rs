use crate::cards;
use crate::settings;

pub fn request(cache: &cards::CardImageCache, name: &str) {
    if cache.download == settings::DownloadMode::Never {
        return;
    }
    let Some(requests) = &cache.requests else {
        return;
    };
    let pending = cards::CardImageRequest(name.to_owned());
    let _ = requests.unbounded_send(pending);
}

#[cfg(test)]
mod tests {
    use futures::channel::mpsc::unbounded;

    use crate::cards::CardImageCache;
    use crate::settings::DownloadMode;

    use super::request;

    #[test]
    fn test_usage() {
        let cache = CardImageCache::offline();
        request(&cache, "Grizzly Bears");
        assert!(cache.requests.is_none());
    }

    #[test]
    fn never_mode_does_not_request() {
        let (sender, mut receiver) = unbounded();
        let cache = CardImageCache {
            download: DownloadMode::Never,
            requests: Some(sender),
            ..CardImageCache::offline()
        };
        request(&cache, "Grizzly Bears");
        assert!(receiver.try_recv().ok().is_none());
    }

    #[test]
    fn as_i_play_mode_requests_the_name() {
        let (sender, mut receiver) = unbounded();
        let cache = CardImageCache {
            download: DownloadMode::AsIPlay,
            requests: Some(sender),
            ..CardImageCache::offline()
        };
        request(&cache, "Grizzly Bears");
        let pending = receiver.try_recv().ok().unwrap();
        assert_eq!(pending.as_str(), "Grizzly Bears");
    }
}
