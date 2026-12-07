use std::sync::Arc;

use crate::cards;

pub fn svg_options(
    _face: &cards::FieldTileFace,
    art_bytes: Arc<Vec<u8>>,
) -> usvg::Options<'static> {
    usvg::Options {
        fontdb: Arc::clone(cards::FieldTileFace::font_database()),
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(move |_href: &str, _options: &usvg::Options| {
                Some(usvg::ImageKind::JPEG(Arc::clone(&art_bytes)))
            }),
            ..usvg::ImageHrefResolver::default()
        },
        ..usvg::Options::default()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::svg_options;

    #[test]
    fn test_usage() {
        let face =
            cards::FieldTileFace::from(&PreviewCard::new((GRIZZLY_BEARS.definition)()).build());
        let options = svg_options(&face, Arc::new(Vec::new()));
        assert_eq!(options.fontdb.faces().count(), 2);
    }
}
