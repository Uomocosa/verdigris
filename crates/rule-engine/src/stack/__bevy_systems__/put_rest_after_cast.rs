use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};
use vocabulary::logic::Effect;
use vocabulary::terms;

use crate::Did;
use crate::EXILE;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

pub fn put_rest_after_cast(
    mut casts: MessageReader<Did<events::CastDuringResolution>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut pending: ResMut<stack::PendingTopCards>,
    mut commands: Commands,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left: zones::LeftZoneLookup,
    answers: rules::Rules,
) {
    let may = may.as_mut();
    for cast in casts.read() {
        let cast = (**cast).clone();
        let Some(position) = pending.iter().position(|entry| {
            entry.outstanding > 0
                && entry.source == cast.source
                && entry.player == cast.player
                && match entry.kind {
                    stack::PendingTopKind::Exile => {
                        entry.found.is_some_and(|found| left.chain_contains(cast.card, found))
                    }
                    stack::PendingTopKind::Reveal => {
                        entry.cards.iter().any(|card| left.chain_contains(cast.card, *card))
                    }
                }
        }) else {
            continue;
        };
        let Some(entry) = pending.get_mut(position) else {
            continue;
        };
        entry.outstanding = entry.outstanding.saturating_sub(1);
        let spell = entry.spell;
        if entry.outstanding > 0 {
            let _ = may.answer_choose(spell);
            continue;
        }
        let entry = pending.remove(position);
        let not_cast: Vec<Entity> = entry
            .cards
            .iter()
            .map(|card| left.current(*card))
            .filter(|card| match entry.kind {
                stack::PendingTopKind::Exile => {
                    in_zones.get(*card).is_ok_and(|zone| lookup.contains(EXILE, **zone))
                }
                stack::PendingTopKind::Reveal => lookup
                    .find(terms::ZoneName::from(entry.zone), Some(entry.player))
                    .is_some_and(|library| in_zones.get(*card).is_ok_and(|held| **held == library)),
            })
            .collect();
        match entry.kind {
            stack::PendingTopKind::Exile => {
                bevy::log::debug!(
                    target: "verdigris::701.13a",
                    source = ?entry.source,
                    spell = ?entry.spell,
                    cast = cast.cast,
                    not_cast = not_cast.len(),
                    "701.13a: the cast is finished, putting the cards that weren't cast on the bottom after it"
                );
            }
            stack::PendingTopKind::Reveal => {
                bevy::log::debug!(
                    target: "verdigris::701.20a",
                    source = ?entry.source,
                    spell = ?entry.spell,
                    cast = cast.cast,
                    not_cast = not_cast.len(),
                    "701.20a: every cast is finished, putting the revealed cards that weren't cast on the bottom after them"
                );
            }
        }
        let follow_up = rules::FollowUp {
            source: entry.source,
            player: entry.player,
            cause: entry.cause,
            created: not_cast,
            pair: None,
            battlefield_target: None,
            is_agreed: false,
            replaces_controller_only_if_placeholder: false,
        };
        if let Some(rest) = &entry.rest {
            match entry.kind {
                stack::PendingTopKind::Exile => {
                    follow_up.perform(rest, &answers, &mut commands);
                }
                stack::PendingTopKind::Reveal => {
                    let _ = follow_up.perform_counting_casts(rest, &answers, &mut commands);
                }
            }
        }
        if may.choose_pending == Some(entry.spell) {
            may.choose_rest = Some(Effect::from_kind(terms::EffectKind::Nothing));
        }
        if may.answer_choose(entry.spell) {
            resolutions.write(stack::Resolution(entry.spell));
        }
    }
}
