use std::collections::BTreeSet;

use crate::cards;
use crate::settings;

pub fn prefetch(cache: &cards::CardImageCache, names: &[String]) {
    if cache.download != settings::DownloadMode::DecksNow {
        return;
    }
    let unique: BTreeSet<&str> = names.iter().map(String::as_str).collect();
    for name in unique {
        cache.request(name);
    }
}

#[cfg(test)]
mod tests {
    use futures::channel::mpsc::unbounded;

    use crate::cards::{CardImageCache, CardImageRequest};
    use crate::settings::DownloadMode;

    use super::prefetch;

    #[test]
    fn test_usage() {
        let (sender, mut receiver) = unbounded::<CardImageRequest>();
        let cache = CardImageCache {
            download: DownloadMode::DecksNow,
            requests: Some(sender),
            ..CardImageCache::offline()
        };
        prefetch(
            &cache,
            &[
                "Forest".to_owned(),
                "Grizzly Bears".to_owned(),
                "Forest".to_owned(),
            ],
        );
        let requested: Vec<String> = std::iter::from_fn(|| receiver.try_recv().ok())
            .map(|request| request.as_str().to_owned())
            .collect();
        assert_eq!(
            requested,
            vec!["Forest".to_owned(), "Grizzly Bears".to_owned()]
        );
    }

    #[test]
    fn as_i_play_mode_does_not_prefetch() {
        let (sender, mut receiver) = unbounded::<CardImageRequest>();
        let cache = CardImageCache {
            download: DownloadMode::AsIPlay,
            requests: Some(sender),
            ..CardImageCache::offline()
        };
        prefetch(&cache, &["Forest".to_owned()]);
        assert!(receiver.try_recv().ok().is_none());
    }
}
