use std::sync::Arc;

use crate::CardFace;
use crate::Pictures;

pub fn svg_options(pictures: &Pictures) -> usvg::Options<'static> {
    let art = pictures.art_jpeg.clone().unwrap_or_else(|| Arc::new(Vec::new()));
    usvg::Options {
        fontdb: Arc::clone(CardFace::font_database()),
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(move |href: &str, _options: &usvg::Options| {
                if href == "card-art" && !art.is_empty() {
                    Some(usvg::ImageKind::JPEG(Arc::clone(&art)))
                } else if href.starts_with("card-noise:") {
                    CardFace::noise_tile(href).map(usvg::ImageKind::PNG)
                } else {
                    None
                }
            }),
            ..usvg::ImageHrefResolver::default()
        },
        ..usvg::Options::default()
    }
}

// no test_usage necessary
