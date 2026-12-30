use mirrorworks::Shape;

use crate::cards;

pub fn picture(
    view: &cards::CardPicture,
    shape: Shape,
    width_px: u32,
) -> Option<cards::TiltSource> {
    let face = view.face(shape);
    let image = face.cached_picture(shape, width_px, &view.pictures)?;
    Some(cards::TiltSource::Picture {
        key: view.picture_key(shape, width_px),
        image,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use mirrorworks::Shape;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards::{CardImageCache, CardPicture, TiltSource};
    use crate::testing::PreviewCard;

    use super::picture;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let view = CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("card");
        let first = picture(&view, Shape::Full, 300).expect("full picture");
        let second = picture(&view, Shape::Full, 300).expect("full picture again");
        let TiltSource::Picture {
            image: first_image, ..
        } = first;
        let TiltSource::Picture {
            image: second_image,
            ..
        } = second;
        assert!(Arc::ptr_eq(&first_image, &second_image));
        assert_eq!(first_image.dimensions(), (300, 419));
    }
}
