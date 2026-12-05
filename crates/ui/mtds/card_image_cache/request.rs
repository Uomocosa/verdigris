use crate::cards::{CardImageCache, CardImageRequest};

pub fn request(cache: &CardImageCache, name: &str) {
    let Some(requests) = &cache.requests else {
        return;
    };
    let pending = CardImageRequest(name.to_owned());
    let _ = requests.unbounded_send(pending);
}

#[cfg(test)]
mod tests {
    use crate::cards::CardImageCache;

    use super::request;

    #[test]
    fn test_usage() {
        let cache = CardImageCache::offline();
        request(&cache, "Grizzly Bears");
        assert!(cache.requests.is_none());
    }
}
