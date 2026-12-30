use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, InteractiveElement as _, IntoElement,
    ParentElement as _, SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled,
    Window, div, px,
};
use mirrorworks::Shape;

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::cards::{self, CardImageCache};
use crate::views;

const FAN_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn fan_card_face(
    card: &CardSnapshot,
    slot: f32,
    spawn_from: f32,
    visible: usize,
    is_hovered: bool,
    scales: (f32, f32, f32, f32),
    on_click: Option<views::ClickHandler>,
    cache: &CardImageCache,
    scale_factor: f32,
    renderer: gpui::SvgRenderer,
) -> AnyElement {
    let (scale, fan_scale, hover_scale, card_height_design) = scales;
    if card.visibility != CardVisibility::Front {
        return views::HandFan::scaled_card_face(
            card,
            scale,
            card_height_design,
            on_click,
            scale_factor,
            &renderer,
        );
    }
    let target_scale = if is_hovered { hover_scale } else { 1.0 };
    let target_width_px = cards::TiltedImage::whole_number(
        card_height_design * views::CARD_ASPECT * fan_scale * target_scale * scale_factor,
    );
    let source = cards::CardPicture::try_from_card(card, cache)
        .and_then(|picture| picture.picture(Shape::Full, target_width_px.max(1)));
    let Some(source) = source else {
        return views::HandFan::scaled_card_face(
            card,
            scale,
            card_height_design,
            on_click,
            scale_factor,
            &renderer,
        );
    };
    let width = card_height_design * views::CARD_ASPECT * scale;
    let height = card_height_design * scale;
    let bits = card.entity.to_bits();
    let tilt = if is_hovered {
        0.0
    } else {
        views::HandFan::tilt_at(slot, visible)
    };
    let tilt_from = views::HandFan::tilt_at(spawn_from, visible);
    let shadows = is_hovered.then(|| cards::CardPicture::actionable_shadows(card, width));
    let cost_symbols = card.cost_now.clone().unwrap_or_else(|| card.mana_cost());
    div()
        .with_spring(
            ("hand-fan-tilt", bits),
            SpringAnimation::new(FAN_SPRING).to(tilt).from(tilt_from),
            move |tilted, degrees| {
                let mut face = div().id(bits).relative().w(px(width)).h(px(height));
                if !cost_symbols.is_empty() {
                    face = face.child(
                        cards::CostPlate {
                            width,
                            mana_symbols: cost_symbols.clone(),
                        }
                        .element(&renderer, scale_factor),
                    );
                }
                face = face.child(cards::TiltedImage {
                    source: source.clone(),
                    degrees,
                    width,
                    height,
                });
                if let Some(shadows) = shadows.clone() {
                    face = face.rounded(px(cards::HandCard::corner_radius(width))).shadow(shadows);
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
