use crate::card_images::{FetchedCardImage, ImageFetchError};

pub trait ImageSource: Send + Sync {
    fn fetch(&self, name: &str) -> Result<FetchedCardImage, ImageFetchError>;

    fn fetch_printed(&self, name: &str, _id: &str) -> Result<FetchedCardImage, ImageFetchError> {
        self.fetch(name)
    }
}

impl<F> ImageSource for F
where
    F: Fn(&str) -> Result<FetchedCardImage, ImageFetchError> + Send + Sync,
{
    #[rustfmt::skip]
    fn fetch(&self, name: &str) -> Result<FetchedCardImage, ImageFetchError> { self(name) }
}

#[cfg(test)]
mod tests {
    use crate::card_images::FetchedCardImage;
    use crate::card_images::traits::image_source::ImageSource;

    #[test]
    fn test_usage() {
        let source = |name: &str| {
            Ok(FetchedCardImage {
                id: name.to_owned(),
                artist: None,
                printed: None,
                art_crop: Vec::new(),
            })
        };
        let image = source.fetch("Grizzly Bears").unwrap();
        assert_eq!(image.id, "Grizzly Bears");
    }
}
