use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement as _, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement as _, Styled, StyledImage as _, Window, div, img, px, rgb,
};

use crate::cards::{self, CardImageCache, CardImageKind};
use crate::views;

pub fn render_once_render(
    view: cards::HandCard,
    _window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    cx.default_global::<CardImageCache>();
    let images = cx.global::<CardImageCache>();
    let width = view.width;
    let inner_width =
        width * 2.0_f32.mul_add(-(cards::FRAME_PADDING_RATIO + cards::RIM_WIDTH_RATIO), 1.0);
    let scale = width / cards::CARD_REFERENCE_WIDTH;
    let tint = cards::CardFrame::frame_tint(&view.card.colors());
    let name = view.card.name().to_owned();
    let art_path = images.path_for(&name, CardImageKind::ArtCrop);
    if !art_path.exists() {
        images.request(&name);
    }
    let art = if art_path.exists() {
        img(art_path.as_path())
            .object_fit(ObjectFit::Cover)
            .size_full()
            .rounded(px(2.0 * scale))
            .border(px(width * cards::ART_BORDER_RATIO))
            .border_color(rgb(cards::INK))
            .into_any_element()
    } else {
        div().size_full().bg(rgb(tint)).into_any_element()
    };
    let counter_badge = cards::HandCard::counter_badge(&view.card.counter_labels(), width);
    let children: Vec<AnyElement> = vec![
        cards::NameBar {
            width: inner_width,
            height: width * cards::NAME_BAR_HEIGHT_RATIO,
            text_size: width * cards::NAME_TEXT_RATIO,
            name,
            mana_symbols: view.mana_symbols.clone(),
            tint,
        }
        .element(),
        div()
            .relative()
            .w(px(inner_width))
            .h(px(width * cards::ART_HEIGHT_RATIO))
            .child(art)
            .children(counter_badge)
            .into_any_element(),
        cards::TypeBar {
            width: inner_width,
            text: view.card.type_line(),
            tint,
        }
        .element(),
        cards::TextBox {
            width: inner_width,
            lines: view.card.rules_text(),
        }
        .element(),
    ];
    let mut tile = div().id(view.card.entity.to_bits()).relative().child(
        cards::CardFrame {
            width,
            height: width / views::CARD_ASPECT,
            corner_radius: width * cards::FRAME_CORNER_RATIO,
            padding: width * cards::FRAME_PADDING_RATIO,
            rim_width: width * cards::RIM_WIDTH_RATIO,
            colors: view.card.colors(),
            shadows: cards::CardFrame::actionable_shadows(&view.card),
            children,
        }
        .element(),
    );
    if view.card.is_creature() && view.card.power_toughness().is_some() {
        let frame_inset = width * (cards::FRAME_PADDING_RATIO + cards::RIM_WIDTH_RATIO);
        tile = tile.child(
            cards::PtBox {
                width: width * cards::PT_WIDTH_RATIO,
                height: width * cards::PT_HEIGHT_RATIO,
                corner_radius: width * cards::PT_RADIUS_RATIO,
                border_width: width * cards::RIM_WIDTH_RATIO,
                text_size: width * cards::PT_TEXT_RATIO,
                bottom_inset: width.mul_add(cards::PT_BOTTOM_INSET_RATIO, frame_inset),
                right_inset: frame_inset,
                card: view.card.clone(),
            }
            .element(),
        );
    }
    if let Some(on_click) = view.on_click {
        tile.on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                on_click(event, window, app);
            },
        )
    } else {
        tile
    }
}

// no test_usage necessary
