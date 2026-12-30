use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, ResMut};
use magic_vocabulary::logic::Effect;
use magic_vocabulary::terms;

use crate::Did;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 608.2g If an effect gives a player the option to pay mana, they may activate mana abilities
/// before taking that action. If an effect specifically instructs or allows a player to cast a
/// spell during resolution, they do so by following the steps in rules 601.2a–i, except no player
/// receives priority after it’s cast. That spell becomes the topmost object on the stack, and the
/// currently resolving spell or ability continues to resolve, which may include casting other
/// spells this way. No other spells can normally be cast and no other abilities can normally be
/// activated during resolution.
///
/// # Notes
///
/// The currently resolving spell or ability continuing to resolve after a cast during resolution
/// is the hold the library-top rules share: exiling from the top (701.13a) and revealing from the
/// top (701.20a) each hold what follows their cast in a pending record, and this system applies
/// that rest when `Did<CastDuringResolution>` reports the last cast has finished, with the cards
/// that weren’t cast as its created objects. A cast announced by the follow-up’s first instruction
/// is counted by the rule that owns the follow-up; this system only releases the hold and applies
/// the rest through `rules::FollowUp`. The rest applied here is the pending record's, so a
/// `choose_rest` already held for the instructions after the reveal or exile is kept (only
/// a synthesized nothing rest is written when none is held): releasing the hold resumes
/// those instructions after this rest (608.2c).
pub fn r608_2g_put_rest_after_cast(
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
        let not_cast = entry.not_cast(&lookup, &in_zones, &left);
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
        let follow_up = rules::FollowUp::new(entry.source, entry.player, entry.cause, not_cast);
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
        if may.choose_pending == Some(entry.spell) && may.choose_rest.is_none() {
            may.choose_rest = Some(Effect::from_kind(terms::EffectKind::Nothing));
        }
        if may.answer_choose(entry.spell) {
            resolutions.write(stack::Resolution(entry.spell));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use bevy::prelude::Entity;

    use crate::EXILE;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::zones;

    #[test]
    fn the_rest_goes_on_the_bottom_when_the_cast_during_resolution_finishes() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([BLOODBRAID_ELF]).mana_pool(mana![2, R, G]).library([
                MOUNTAIN,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;
        let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.accept()])?;
        assert!(
            game.player(p1).cards_in(EXILE).has(MOUNTAIN),
            "608.2g: the resolving spell continues after the cast, so the rest waits in exile while the cast is still being paid for"
        );
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        assert!(game.stack().has(LIGHTNING_BOLT));
        assert!(game.stack().has(BLOODBRAID_ELF));

        let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
        let remaining = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
        });
        let names: Vec<String> = remaining
            .iter()
            .map(|card| {
                game.get::<cards::CardDefinition>(*card)
                    .map_or_default(|definition| definition.name.as_str().to_owned())
            })
            .collect();
        assert_eq!(names.first().map(String::as_str), Some("Grizzly Bears"));
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"Mountain".to_string()));
        assert!(!names.contains(&"Lightning Bolt".to_string()));
        assert!(
            game.player(p1).cards_in(EXILE).has_no(MOUNTAIN),
            "608.2g: once the cast finished, the rest was put on the bottom"
        );

        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 17);
        assert!(game.moved(bolt).to(crate::GRAVEYARD).of(p1));
        Ok(())
    }
}
