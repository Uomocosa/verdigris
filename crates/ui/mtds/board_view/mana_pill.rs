use std::sync::Arc;

use gpui::{AnyElement, IntoElement, ParentElement, Styled, SvgRenderer, div, px, rgb, rgba};
use verdigris_server::{ManaCostSymbol, PlayerView};

use crate::cards;
use crate::constants;
use crate::views;
use crate::{BoardLayout, CardView};

pub fn mana_pill(player: &PlayerView, layout: &BoardLayout) -> Option<AnyElement> {
    let _ = CardView::IS_TAPPED;
    let pool = &player.mana_pool;
    let symbols: Vec<ManaCostSymbol> = [
        (ManaCostSymbol::White, pool.white),
        (ManaCostSymbol::Blue, pool.blue),
        (ManaCostSymbol::Black, pool.black),
        (ManaCostSymbol::Red, pool.red),
        (ManaCostSymbol::Green, pool.green),
        (ManaCostSymbol::Colorless, pool.colorless),
    ]
    .into_iter()
    .flat_map(|(symbol, count)| std::iter::repeat_n(symbol, usize::try_from(count).unwrap_or(0)))
    .collect();
    if symbols.is_empty() {
        return None;
    }
    let scale = layout.scale;
    let avatar = layout.avatar_rect(player.seat == 1);
    let renderer = SvgRenderer::new(Arc::new(()));
    let mut pill = div()
        .absolute()
        .left(px(12.0f32.mul_add(scale, avatar.x + avatar.width)))
        .top(px(28.0f32.mul_add(-scale, avatar.y + avatar.height)))
        .rounded(px(14.0 * scale))
        .bg(rgba(views::BADGE_BACKGROUND))
        .border(px(1.0 * scale))
        .border_color(rgb(constants::BRASS))
        .px(px(8.0 * scale))
        .py(px(4.0 * scale))
        .flex()
        .flex_row()
        .gap(px(4.0 * scale));
    for symbol in symbols {
        pill = pill.child(
            cards::ManaSymbolIcon {
                symbol,
                diameter: 20.0 * scale,
            }
            .element(&renderer, 1.0),
        );
    }
    Some(pill.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::mana_pill;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let me = view.view.players.first().expect("two players");
        assert!(
            mana_pill(me, &layout).is_none(),
            "an empty pool draws nothing"
        );
    }
}
