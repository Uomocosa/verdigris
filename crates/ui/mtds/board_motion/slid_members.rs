use crate::BoardMotion;
use crate::SlideMember;
use crate::SlideMotion;

#[must_use]
pub fn slid_members(state: &BoardMotion, slide: &SlideMotion, elapsed_ms: u32) -> Vec<SlideMember> {
    slide
        .members
        .iter()
        .map(|member| {
            let origin = member.card.origin_entity;
            let from_rect = state
                .slides
                .iter()
                .find(|old| old.members.iter().any(|seen| seen.card.origin_entity == origin))
                .and_then(|old_slide| {
                    old_slide.members.iter().find(|seen| seen.card.origin_entity == origin).map(
                        |old_member| {
                            let t = BoardMotion::local_t(
                                elapsed_ms,
                                old_slide.delay_ms,
                                old_slide.duration_ms,
                            );
                            BoardMotion::lerp_rect(
                                old_member.from_rect,
                                old_member.to_rect,
                                BoardMotion::ease_out(t),
                            )
                        },
                    )
                })
                .or_else(|| {
                    state
                        .flights
                        .iter()
                        .find(|old_flight| old_flight.to_card.origin_entity == origin)
                        .map(|current| BoardMotion::flight_rect_at(current, elapsed_ms))
                })
                .or_else(|| {
                    state
                        .taps
                        .iter()
                        .find(|old_tap| old_tap.to_card.origin_entity == origin)
                        .map(|current| BoardMotion::tap_rect_at(current, elapsed_ms))
                })
                .unwrap_or(member.from_rect);
            SlideMember {
                from_rect,
                ..member.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;
    use crate::{BoardMotion, SlideMember, SlideMotion, ZoneKind};

    use super::slid_members;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let rect = layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let slide = SlideMotion {
            card: card.clone(),
            zone: ZoneKind::Battlefield,
            seat: 0,
            from_rect: rect,
            to_rect: layout::Rect {
                x: 100.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            angle_degrees: 0.0,
            pile_count: 0,
            members: vec![SlideMember {
                card,
                from_rect: rect,
                to_rect: rect,
            }],
            delay_ms: 0,
            duration_ms: 200,
        };
        let members = slid_members(&BoardMotion::default(), &slide, 0);
        assert_eq!(members.len(), 1);
    }
}
