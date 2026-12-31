use bevy::prelude::Entity;
use gpui::Context;
use verdigris_rule_engine::zones;

use crate::BoardView;
use crate::views;

pub fn click_card(
    view: &mut BoardView,
    target: &views::CardClickTarget,
    cx: &mut Context<BoardView>,
) {
    let seat = usize::try_from(target.player).unwrap_or(usize::MAX);
    let Some(seat_player) = view.engine.players.get(seat).copied() else {
        return;
    };
    let board = view.engine.snapshot(seat);
    let Some(player) = board.players.get(seat) else {
        return;
    };
    let zone_cards = match target.zone {
        zones::ZoneName::Hand => &player.hand,
        zones::ZoneName::Battlefield => &player.battlefield,
        zones::ZoneName::Graveyard => &player.graveyard,
        zones::ZoneName::Library => &player.library,
        _ => return,
    };
    let Some(card) = zone_cards.iter().find(|card| card.entity.to_bits() == target.card.id) else {
        return;
    };
    let Some((player, action)) =
        view.engine.action_for_click(Entity::from(seat_player), card, target.zone)
    else {
        return;
    };
    view.apply(player, action, cx);
}

// no test_usage necessary
