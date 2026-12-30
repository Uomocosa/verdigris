use std::collections::BTreeMap;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, With};

use magic_vocabulary::logic::event::Event as _;

use crate::Attempt;
use crate::Did;
use crate::cards;
use crate::events;
use crate::players;

/// 903.10a A player who’s been dealt 21 or more combat damage by the same commander over the
/// course of the game loses the game. (This is a state-based action. See rule 704.)
///
/// # Notes
///
/// Combat damage is counted per commander card name (see `CommanderCombatDamage`): a
/// commander’s object changes at every zone change (400.7) while its designation does not
/// (903.3), and two commanders with partner are counted separately (702.124d). Two
/// same-named commanders of one player would merge into one count; deck construction
/// (903.5b: no two cards with the same name) makes that unreachable in a real Commander deck.
/// Damage dealt by a copy of a commander is counted under the copy’s printed name. Each
/// combat damage event dealt by a commander to a player is recorded on that player
/// (`record_commander_combat_damage`, chained before the loss check in the same
/// state-based-actions set).
pub fn r903_10a_commander_damage() -> ScheduleConfigs<ScheduleSystem> {
    (record_commander_combat_damage, lose_at_twenty_one).chain()
}

fn lose_at_twenty_one(
    mut losses: MessageWriter<Attempt<events::LoseGame>>,
    players: Query<
        (bevy::prelude::Entity, &players::CommanderCombatDamage),
        players::StillInTheGame,
    >,
) {
    for (player, damage) in players.iter() {
        if damage.any_at_least(21) {
            bevy::log::trace!(
                target: "verdigris::903.10a",
                player = ?player,
                "903.10a: a player has been dealt 21 or more combat damage by the same commander; that player loses the game"
            );
            losses.write(Attempt(events::LoseGame {
                player: players::PlayerId(player),
            }));
        }
    }
}

fn record_commander_combat_damage(
    mut damage: MessageReader<Did<events::DealDamage>>,
    mut commands: Commands,
    sources: Query<&cards::CardDefinition, With<cards::Commander>>,
    recipients: Query<&players::CommanderCombatDamage>,
    player_entities: Query<(), With<players::Player>>,
) {
    let mut recorded_by_recipient: BTreeMap<Entity, players::CommanderCombatDamage> =
        BTreeMap::new();
    for Did(dealt) in damage.read() {
        if dealt.cause != events::AssignCombatDamage::ID {
            continue;
        }
        if player_entities.get(dealt.recipient).is_err() {
            continue;
        }
        let Ok(definition) = sources.get(dealt.source) else {
            continue;
        };
        let commander_name = definition.name.as_str();
        let recorded = recorded_by_recipient.entry(dealt.recipient).or_insert_with(|| {
            recipients
                .get(dealt.recipient)
                .cloned()
                .unwrap_or_else(|_| players::CommanderCombatDamage::new())
        });
        recorded.record(commander_name, dealt.amount);
        bevy::log::trace!(
            target: "verdigris::903.10a",
            ?commander_name,
            recipient = ?dealt.recipient,
            amount = dealt.amount,
            total_from_this_commander = recorded.damage_from(commander_name),
            "903.10a: combat damage from a commander recorded"
        );
    }
    for (recipient, recorded) in recorded_by_recipient {
        commands.entity(recipient).insert(recorded);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::COMMAND_ZONE;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn twenty_one_combat_damage_from_the_same_commander_loses_the_game() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([RUST_GOLIATH]).mana_pool(mana![10]),
            P2.life(40),
        ]);
        let [goliath] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(RUST_GOLIATH)?;
        game.play([p1.cast(goliath).pass_priority(), p2.pass_priority()])?;

        let mut last_turn = 1;
        for hit in 1..=3 {
            game.advance_to_next_turn_of(p1, last_turn)?;
            last_turn = game.turn().number;
            let before = game.life(p2);
            let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
            game.play([
                p1.pass_to(turns::Step::DeclareAttackers),
                p2.pass_to(turns::Step::DeclareAttackers),
                p1.declare_attackers([goliath]),
            ])?;
            game.pass_until_life_drops(p2, before - 10)?;
            if hit < 3 {
                assert!(
                    !game.has_lost(p2),
                    "903.10a: {hit}0 combat damage from the same commander is not yet 21",
                );
            }
        }

        assert!(
            game.has_lost(p2),
            "903.10a: 21 or more combat damage by the same commander over the course of the game loses the game"
        );
        Ok(())
    }

    #[test]
    fn partner_commanders_damage_is_counted_separately() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([AKROMA_VISION_OF_IXIDOR, BRINELIN_THE_MOON_KRAKEN])
                .life(40)
                .mana_pool(mana![11, W, W, U, U]),
            P2.life(50),
        ]);
        let [akroma] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(AKROMA_VISION_OF_IXIDOR)?;
        let [brinelin] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(BRINELIN_THE_MOON_KRAKEN)?;
        game.play([
            p1.cast(akroma).pass_priority(),
            p2.pass_priority(),
            p1.cast(brinelin).pass_priority(),
            p2.pass_priority(),
        ])?;

        let mut last_turn = 1;
        for attack in 1..=4 {
            game.advance_to_next_turn_of(p1, last_turn)?;
            last_turn = game.turn().number;
            let before = game.life(p2);
            let [akroma] =
                game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AKROMA_VISION_OF_IXIDOR)?;
            let [brinelin] =
                game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BRINELIN_THE_MOON_KRAKEN)?;
            game.play([
                p1.pass_to(turns::Step::DeclareAttackers),
                p2.pass_to(turns::Step::DeclareAttackers),
                p1.declare_attackers([akroma, brinelin]),
            ])?;
            game.pass_until_life_drops(p2, before - if attack < 4 { 12 } else { 6 })?;
            if attack < 4 {
                assert!(
                    !game.has_lost(p2),
                    "702.124d: damage from each of two commanders is considered separately (attack {attack})"
                );
            }
        }
        assert!(
            game.has_lost(p2),
            "903.10a/702.124d: 24 combat damage from Akroma over four combats, counted separately from Brinelin, loses the game"
        );
        Ok(())
    }
}
