use gpui::{App, IntoElement, ParentElement as _, Styled as _, Window, div, img, px};

use crate::cards;

pub fn render_once_render(
    view: cards::FieldTilePicture,
    window: &Window,
    _cx: &mut App,
) -> impl IntoElement {
    let cards::FieldTilePicture {
        face,
        degrees,
        width,
        height,
    } = view;
    let layout_box = div().relative().w(px(width)).h(px(height));
    let scale = window.scale_factor();
    let width_px = cards::TiltedImage::whole_number(width * scale);
    let height_px = cards::TiltedImage::whole_number(height * scale);
    let Some(picture) = face.cached_picture(width_px, height_px) else {
        return layout_box;
    };
    let source = cards::TiltSource::Picture {
        key: face.picture_key(),
        image: picture,
    };
    let Some(image) = cards::TiltedImage::rotated(
        &source,
        cards::TiltedImage::whole_degrees(degrees),
        width_px,
        height_px,
    ) else {
        return layout_box;
    };
    let (box_width, box_height) = cards::TiltedImage::rotated_bounds(width, height, degrees);
    layout_box.child(
        img(image)
            .absolute()
            .left(px((width - box_width) * 0.5))
            .top(px((height - box_height) * 0.5))
            .w(px(box_width))
            .h(px(box_height)),
    )
}

// no test_usage necessary
