use futures::channel::mpsc::{UnboundedReceiver, unbounded};

use crate::cards;

pub fn subscribe(cache: &cards::CardImageCache) -> UnboundedReceiver<cards::ImageReady> {
    let (sender, receiver) = unbounded();
    if let Ok(mut senders) = cache.ready.lock() {
        senders.push(sender);
    }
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
        let signal = cards::ImageReady {
            name: "Grizzly Bears".to_owned(),
            kind: cards::CardImageKind::ArtCrop,
        };
        if let Ok(senders) = cache.ready.lock()
            && let Some(sender) = senders.first()
        {
            sender.unbounded_send(signal.clone()).unwrap();
        }
        let received = futures::executor::block_on(ready.next()).unwrap();
        assert_eq!(received, signal);
    }
}
