use crate::events;
use bevy::prelude::{Commands, Has, MessageReader, MessageWriter, Query, ResMut};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::Did;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::cards;
use crate::zones;

/// 400.6. If an object would move from one zone to another, determine what event is moving the
/// object.
///
/// If the object is moving to a public zone and its owner will be able to look at it in that zone,
/// its owner looks at it to see if it has any abilities that would affect the move. If the object
/// is moving to the battlefield, each other player who will be able to look at it in that zone does
/// so. Then any appropriate replacement effects, whether they come from that object or from
/// elsewhere, are applied to that event. If any effects or rules try to do two or more
/// contradictory or mutually exclusive things to a particular object, that object’s controller—or
/// its owner if it has no controller—chooses which effect to apply, and what that effect does.
/// (Note that multiple instances of the same thing may be mutually exclusive; for example, two
/// simultaneous “destroy” effects.) Then the event moves the object.
///
/// # See also
///
/// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s, it goes
/// to its owner’s corresponding zone.
///
/// 404.1. A player’s graveyard is their discard pile. Any object that’s countered, discarded,
/// destroyed, or sacrificed is put on top of its owner’s graveyard, as is any instant or sorcery
/// spell that’s finished resolving. Each player’s graveyard starts out empty.
///
/// 701.8a To destroy a permanent, move it from the battlefield to its owner’s graveyard.
///
/// 701.13a To exile an object, move it to the exile zone from wherever it is. See rule 406,
/// “Exile.”
///
/// 110.2a If an effect instructs a player to put an object onto the battlefield, that object
/// enters the battlefield under that player’s control unless the effect states otherwise.
///
/// 610.3c An object returned to the battlefield this way returns under its owner’s control unless
/// otherwise specified.
///
/// 122.6a If an object enters the battlefield with counters on it, the effect causing the object to
/// be given counters may specify which player puts those counters on it. If the effect doesn’t
/// specify a player, the object’s controller puts those counters on it.
///
/// # Notes
///
/// 400.3 is applied when the move is announced: `to` already names the real destination zone.
/// Entries are handed to `EnterTheBattlefield` (603.6a), whose move is performed by 110.1. Every
/// card text that enters the battlefield today names `under(OWNER)` (110.2a, 610.3c), so the
/// entering object's controller is its owner; an effect naming another player is not yet carried
/// by the event. 400.4a (a non-permanent card that would enter stays where it is) is not checked.
/// The event is registered after `DealDamage` so the 704.5g burial it performs is recorded after
/// the 120.3 damage result that caused it.
pub fn r400_6_move_to_zone(
    mut moves: MessageReader<Resolve<events::MoveToZone>>,
    mut entering: MessageWriter<Attempt<events::EnterTheBattlefield>>,
    mut did_moves: MessageWriter<Did<events::MoveToZone>>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    objects: Query<(&cards::CardDefinition, &cards::Owner, Has<cards::Token>)>,
    in_zones: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
) {
    for event in moves.read() {
        let Ok((definition, owner, has_token)) = objects.get(event.object) else {
            bevy::log::trace!(target: "verdigris::400.6", performed = false, reason = "no object", ?event.object, "move");
            continue;
        };
        let Ok(in_zone) = in_zones.get(event.object) else {
            bevy::log::trace!(target: "verdigris::400.6", performed = false, reason = "no in-zone", ?event.object, "move");
            continue;
        };
        if event.from.is_some_and(|from| **in_zone != from) {
            bevy::log::trace!(target: "verdigris::400.6", performed = false, reason = "from changed", ?event.object, "move");
            continue;
        }
        if zones.contains(BATTLEFIELD, event.to) {
            bevy::log::trace!(target: "verdigris::400.6", performed = true, entering = true, ?event.object, to = ?event.to, "move");
            commands.entity(event.object).insert(cards::Controller(**owner));
            entering.write(Attempt(events::EnterTheBattlefield {
                permanent: event.object,
            }));
            did_moves.write(Did((**event).clone()));
            **state_based_actions_performed = true;
            continue;
        }
        bevy::log::trace!(target: "verdigris::400.6", performed = true, entering = false, ?event.object, to = ?event.to, "move");
        zones::move_object(
            &mut commands,
            event.object,
            definition.clone(),
            *owner,
            has_token.then_some(cards::Token),
            event.to,
        );
        did_moves.write(Did((**event).clone()));
        **state_based_actions_performed = true;
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::zones;
    use crate::{BATTLEFIELD, CLEANUP, GRAVEYARD, HAND};

    #[test]
    fn unsummon_returns_a_creature_to_its_owners_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([UNSUMMON]).mana_pool(mana![U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(unsummon).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(HAND).of(p2));
        assert!(game.player(p2).cards_in(GRAVEYARD).has_no(GRIZZLY_BEARS));
        assert!(
            game.did_rows::<events::MoveToZone>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*bears).to_bits()))
        );
        Ok(())
    }

    #[test]
    fn exiled_knight_tokens_move_to_their_owners_exile_zone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([WAYLAY]).mana_pool(mana![2, W]), P2]);
        let [waylay] = game.player(p1).cards_in(HAND).exactly::<1>(WAYLAY)?;
        game.play([p1.cast(waylay).pass_priority(), p2.pass_priority()])?;
        let [knight_1, knight_2, knight_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(KNIGHT_TOKEN)?;

        game.play([p1.pass_to(CLEANUP), p2.pass_to(CLEANUP)])?;
        assert_eq!(game.turn().step, turns::Step::Cleanup);
        game.play([p1.pass_priority()])?;
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order their triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 3);
        game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
        for _ in 0..3 {
            game.play([p1.pass_priority(), p2.pass_priority()])?;
        }

        assert!(!game.card(knight_1).is_in(BATTLEFIELD).of(p1));
        assert!(!game.card(knight_2).is_in(BATTLEFIELD).of(p1));
        assert!(!game.card(knight_3).is_in(BATTLEFIELD).of(p1));
        assert!(!game.card(knight_1).is_in(GRAVEYARD).of(p1));
        assert!(
            game.did_rows::<events::MoveToZone>()
                .iter()
                .any(|row| row.arg == *events::MoveToZone::OBJECT
                    && row.value == frogmyr::Value::Entity((*knight_1).to_bits()))
        );
        let exile_record = game
            .get::<zones::LeftZone>(Entity::from(knight_1))
            .expect("exiled token leaves a record");
        assert!(game.app.world().get_entity(*exile_record).is_err());
        Ok(())
    }
}
