use crate::cards;

pub trait ImageSource: Send + Sync {
    fn fetch(&self, name: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError>;

    fn fetch_printed(
        &self,
        name: &str,
        _id: &str,
    ) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {
        self.fetch(name)
    }
}

impl<F> ImageSource for F
where
    F: Fn(&str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> + Send + Sync,
{
    #[rustfmt::skip]
    fn fetch(&self, name: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> { self(name) }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cards::traits::image_source::ImageSource;

    #[test]
    fn test_usage() {
        let source = |name: &str| {
            Ok(cards::FetchedCardImage {
                id: name.to_owned(),
                artist: None,
                printed: None,
                normal: Vec::new(),
                art_crop: Vec::new(),
            })
        };
        let image = source.fetch("Grizzly Bears").unwrap();
        assert_eq!(image.id, "Grizzly Bears");
    }
}
