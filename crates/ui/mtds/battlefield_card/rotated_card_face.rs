use std::path::Path;

use gpui::{AnyElement, IntoElement, ParentElement as _, Styled as _, div};

use crate::cards;

pub fn rotated_card_face(view: &cards::BattlefieldCard, path: &Path, degrees: f32) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(cards::TiltedImage {
            path: path.to_path_buf(),
            degrees,
            width: view.width,
            height: view.height,
        })
        .into_any_element()
}

// no test_usage necessary
