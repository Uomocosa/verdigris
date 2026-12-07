use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, InteractiveElement as _, IntoElement,
    ParentElement as _, SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled,
    Window, div, px,
};

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::cards::{self, CardImageCache, CardImageKind};
use crate::views;

const FAN_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);
const SCAN_CORNER_RATIO: f32 = 0.045;

pub fn fan_card_face(
    card: &CardSnapshot,
    slot: f32,
    spawn_from: f32,
    page_visible: usize,
    is_hovered: bool,
    scale: f32,
    on_click: Option<views::ClickHandler>,
    cache: &CardImageCache,
) -> AnyElement {
    let path = cache.path_for(card.name(), CardImageKind::Normal);
    if !path.exists() {
        cache.request(card.name());
    }
    if card.visibility != CardVisibility::Front || !path.exists() {
        return views::HandFan::scaled_card_face(card, scale, on_click);
    }
    let width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT * scale;
    let height = views::HAND_CARD_HEIGHT * scale;
    let bits = card.entity.to_bits();
    let tilt = if is_hovered {
        0.0
    } else {
        views::HandFan::tilt_at(slot, page_visible)
    };
    let tilt_from = views::HandFan::tilt_at(spawn_from, page_visible);
    let shadows = is_hovered.then(|| cards::CardFrame::actionable_shadows(card));
    div()
        .with_spring(
            ("hand-fan-tilt", bits),
            SpringAnimation::new(FAN_SPRING).to(tilt).from(tilt_from),
            move |tilted, degrees| {
                let mut face = div().id(bits).relative().w(px(width)).h(px(height)).child(
                    cards::TiltedImage {
                        path: path.clone(),
                        degrees,
                        width,
                        height,
                    },
                );
                if let Some(shadows) = shadows.clone() {
                    face = face.rounded(px(width * SCAN_CORNER_RATIO)).shadow(shadows);
                }
                if let Some(on_click) = on_click.clone() {
                    face = face.on_click(
                        move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                            on_click(event, window, app);
                        },
                    );
                }
                tilted.child(face)
            },
        )
        .into_any_element()
}

// no test_usage necessary
