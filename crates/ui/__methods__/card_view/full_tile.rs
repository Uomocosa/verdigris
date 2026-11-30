use std::path::Path;

use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage as _, div, img, px,
};

use crate::views;

pub fn full_tile(view: &views::CardView, image: Option<&Path>) -> AnyElement {
    image.map_or_else(
        || {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_between()
                .p(px(6.0))
                .child(div().text_xs().child(view.card.name.clone()))
                .child(
                    div().text_xs().justify_end().child(
                        view.card.power_toughness.map_or_else(String::new, |pt| {
                            format!("{}/{}", pt.power, pt.toughness)
                        }),
                    ),
                )
                .into_any_element()
        },
        |path| img(path).object_fit(ObjectFit::Cover).size_full().into_any_element(),
    )
}

// no test_usage necessary
