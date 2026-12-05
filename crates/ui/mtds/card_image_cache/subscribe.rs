use futures::channel::mpsc::{UnboundedReceiver, unbounded};

use crate::cards;

pub fn subscribe(_cache: &cards::CardImageCache) -> UnboundedReceiver<()> {
    let (_sender, receiver) = unbounded();
    receiver
}

#[cfg(test)]
mod tests {
    use futures::StreamExt as _;

    use crate::cards;

    use super::subscribe;

    #[test]
    fn test_usage() {
        let cache = cards::CardImageCache::offline();
        let mut ready = subscribe(&cache);
        assert!(futures::executor::block_on(ready.next()).is_none());
    }
}
