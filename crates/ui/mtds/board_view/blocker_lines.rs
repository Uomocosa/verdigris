use gpui::{AnyElement, IntoElement, Styled, div, px, rgb};

use crate::constants;
use crate::views;
use crate::{BoardLayout, View};
use verdigris_server::MoveKind;

pub fn blocker_lines(
    board: &View,
    layout: &BoardLayout,
    clickables: &[views::Clickable],
    selected_moves: &[u32],
) -> Vec<AnyElement> {
    let mut elements: Vec<AnyElement> = Vec::new();
    let centre_of = |card: u64| {
        clickables
            .iter()
            .filter(|item| item.card == Some(card))
            .map(|item| {
                (
                    f32::mul_add(item.rect.width, 0.5, item.rect.x),
                    f32::mul_add(item.rect.height, 0.5, item.rect.y),
                )
            })
            .max_by(|(ax, _), (bx, _)| ax.partial_cmp(bx).unwrap_or(std::cmp::Ordering::Equal))
    };
    let mut pairs: Vec<(u64, u64)> = Vec::new();
    for candidate in &board.moves {
        if !selected_moves.contains(&candidate.number) {
            continue;
        }
        if let (
            Some(blocker),
            MoveKind::Blocker {
                blocks: Some(attacker),
            },
        ) = (candidate.card, candidate.kind)
        {
            pairs.push((blocker, attacker));
        }
    }
    for player in &board.players {
        for card in &player.battlefield {
            if let Some(attacker) = card.blocking_id {
                pairs.push((card.id, attacker));
            }
        }
    }
    let scale = layout.scale;
    for (blocker, attacker) in pairs {
        let (Some((x1, y1)), Some((x2, y2))) = (centre_of(blocker), centre_of(attacker)) else {
            continue;
        };
        let dx = x2 - x1;
        let dy = y2 - y1;
        let length = dx.hypot(dy);
        let spacing = (6.0 * scale).max(1.0);
        let mut travelled = 0.0_f32;
        loop {
            let fraction = if length <= 0.0 {
                0.0
            } else {
                travelled / length
            };
            elements.push(
                div()
                    .absolute()
                    .left(px(dx.mul_add(fraction, x1 - scale)))
                    .top(px(dy.mul_add(fraction, y1 - scale)))
                    .w(px(2.0 * scale))
                    .h(px(2.0 * scale))
                    .bg(rgb(constants::BRASS))
                    .into_any_element(),
            );
            if travelled >= length {
                break;
            }
            travelled += spacing;
        }
    }
    elements
}

#[cfg(test)]
mod tests {
    use super::blocker_lines;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert!(blocker_lines(&view.view, &layout, &[], &[]).is_empty());
    }
}
