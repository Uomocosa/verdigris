use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::BoardLayout;
use crate::BoardMotion;
use crate::PileMember;
use crate::constants;
use crate::layout;
use crate::views::{BADGE_BACKGROUND, CREAM_TEXT};

pub fn pile_badge_layer(
    members: &[PileMember],
    progress: f32,
    subject_rect: layout::Rect,
    subject_slot_index: usize,
    count: usize,
    layout: &BoardLayout,
) -> Option<AnyElement> {
    if count == 0 {
        return None;
    }
    let anchor = members
        .iter()
        .filter(|member| member.slot_index == 0)
        .map(|member| BoardMotion::lerp_rect(member.from_rect, member.to_rect, progress))
        .next()
        .filter(|_| subject_slot_index != 0)
        .or_else(|| (subject_slot_index == 0).then_some(subject_rect));
    let anchor = anchor?;
    let (back_width, _) = layout.field_card_size(layout::FieldRow::Lands);
    let unit = anchor.width / back_width;
    Some(
        div()
            .absolute()
            .left(px(12.0_f32.mul_add(-unit, anchor.x)))
            .top(px(6.0_f32.mul_add(-unit, anchor.y)))
            .h(px(20.0 * unit))
            .rounded(px(5.0 * unit))
            .bg(rgba(BADGE_BACKGROUND))
            .border(px(unit))
            .border_color(rgb(constants::BRASS))
            .px(px(6.0 * unit))
            .flex()
            .items_center()
            .font_family("Inter")
            .font_weight(FontWeight::BOLD)
            .text_size(px(12.0 * unit))
            .text_color(rgb(CREAM_TEXT))
            .child(format!("\u{00d7}{count}"))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use crate::BoardLayout;
    use crate::PileMember;
    use crate::layout;
    use crate::testing;

    use super::pile_badge_layer;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let rect = layout::Rect {
            x: 20.0,
            y: 20.0,
            width: 110.0,
            height: 86.0,
        };
        let members = vec![PileMember {
            card,
            from_rect: rect,
            to_rect: rect,
            angle_degrees: 0.0,
            slot_index: 0,
        }];
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert!(pile_badge_layer(&members, 1.0, rect, 3, 4, &layout).is_some());
        assert!(pile_badge_layer(&members, 1.0, rect, 3, 0, &layout).is_none());
        let _ = layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
    }
}
