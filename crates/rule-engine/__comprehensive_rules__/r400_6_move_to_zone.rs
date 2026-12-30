use crate::events;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, ResMut};

use crate::BATTLEFIELD;
use crate::Did;
use crate::Resolve;
use crate::STACK;
use crate::StateBasedActionsPerformed;
use crate::cards;
use crate::counters;
use crate::effects;
use crate::stack;
use crate::zones;

type MovingObject<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::CardDefinition,
        &'static cards::Owner,
        Option<&'static cards::Controller>,
        Has<cards::Token>,
        Has<stack::SpellCopy>,
        Has<stack::CardCopy>,
        Option<&'static cards::Enchanting>,
        Option<&'static cards::FaceDown>,
        Option<&'static cards::Bestowed>,
        Option<&'static cards::Prototyped>,
        Option<&'static cards::SplitCast>,
        Option<&'static stack::SplicedCards>,
        Option<(
            &'static cards::Commander,
            Option<&'static cards::CommanderCastsFromCommandZone>,
        )>,
    ),
>;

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
/// 712.8a While a double-faced card is outside the game or in a zone other than the battlefield or
/// stack, it has only the characteristics of its front face.
///
/// 712.13. By default, a resolving double-faced spell that becomes a permanent is put onto the
/// battlefield with the same face up that was face up on the stack.
///
/// 712.14. A double-faced card put onto the battlefield from a zone other than the stack enters
/// the battlefield with its front face up by default.
///
/// # Notes
///
/// 400.3 is applied when the move is announced: `to` already names the real destination zone.
/// Every card text that enters the battlefield today names `under(OWNER)` (110.2a, 610.3c), so
/// the entering object's controller is its owner; an effect naming another player is not yet
/// carried by the event. 400.4a (a non-permanent card that would enter stays where it is) is not
/// checked. The event is registered after `DealDamage` so the 704.5g burial it performs is recorded
/// after the 120.3 damage result that caused it.
///
/// 401.4: a move carrying `library_position` Top is a put “on top of” a library: the new
/// object is put first in the library, where the top card is the first card in its
/// `ZoneContents` (121.1); Bottom and a plain move append it at the end.
///
/// 614.1c "enters with . . ." is a replacement effect on this move: "enters tapped" and "enters
/// with counters" are `Modify` changes applied to the event before it is performed (616.1f), and
/// the entry helper reads only `is_entering_tapped` and `event.counters`. A move’s own counters
/// are put on the new object in any zone (702.62a: “exile it with N time counters on it”).
///
/// 400.7/111.1/103.6a: a created object has no prior zone, so its `from` is absent; the entry
/// helper inserts it into the battlefield without a second move.
///
/// 614.12: "To determine which replacement effects apply and how they apply, check the
/// characteristics of the permanent as it would exist on the battlefield, taking into account
/// replacement effects that have already modified how it enters the battlefield ... and continuous
/// effects that already exist and would apply to the permanent." Filters on the entering object
/// see it as it is now, not as it would exist on the battlefield: Test No Tokens therefore drops
/// `permanent()` and Imposing Sovereign writes `card_type(CREATURE)` instead of `creature()`.
/// Named stopgap (Z6-6). A spell copy moving to a non-battlefield zone keeps
/// `stack::SpellCopy` on the new object, so 704.5e removes it at the next
/// state-based check; entering the battlefield it loses the marker (707.10f).
///
/// 400.7: "An object that moves from one zone to another becomes a new object with no memory
/// of, or relation to, its previous existence." A face-down object therefore does not stay
/// face down on a zone change — this system removes `FaceDown` from the moving object on
/// every move, with one exception: 708.4, "The permanent the spell becomes will be a
/// face-down permanent." A face-down spell moving from the stack to the battlefield keeps
/// its listed characteristics on the entering permanent; a countered face-down spell moving
/// to any other zone is the printed card as a new object (708.9). 702.103b is the same
/// shape: "the permanent it becomes as it resolves will be a bestowed Aura", so `Bestowed`
/// is carried from the stack to the battlefield and removed on every other move. 718.3b /
/// 718.4 are the same shape for prototype: "Both a prototyped spell and the permanent it
/// becomes" have the alternative characteristics, and in every other zone the card has only
/// its normal characteristics, so `Prototyped` is carried stack-to-battlefield only.
/// 709.3b/709.4 are the same shape for a split spell’s `SplitCast`: the half it was
/// cast as (or both halves, fused) is its characteristics on the stack, in every
/// other zone the card is both halves combined, and the permanent a half-spell
/// becomes keeps its half. One attribute of the card itself does survive every zone
/// change: 903.3, “The card retains this designation even when it changes zones” — a
/// commander designation and its 903.8 cast count are carried to the new object here.
///
/// 712.8a/712.13/712.14: which face the new object has is decided in one place,
/// `zones::move_object`, which always spawns the front face up, so a transformed permanent
/// that leaves the battlefield is its front face in hand, graveyard, library or exile (and
/// a double-faced token too). `enter_battlefield` then re-applies the move's face: the
/// stack face for a resolving spell (712.13), the front face from any other zone (712.14),
/// or `MoveToZone::enters_face` when a spell or ability (or a 614.1c `Modify`, e.g.
/// daybound’s “enters transformed”) names one (712.14a). The old entity keeps its up face,
/// so last known information (603.10a, 608.2h) still sees the back face a dying permanent
/// had. Known differences: 712.14a’s “that card stays in its current zone” is modelled
/// here only for a card that isn’t double-faced (the move is skipped, no `Did` is written);
/// 712.13a (a front-face-up double-faced spell entering transformed whose back face is an
/// instant or sorcery face goes to its owner’s graveyard instead) and 712.14b (a modal
/// double-faced card whose front face isn’t a permanent card stays) are not modelled: no
/// card in the pool enters transformed with an instant or sorcery back face, and no modal
/// double-faced card is in the pool (grep `DoubleFacedKind::Modal` fixtures: none).
///
/// 702.47e The spell loses any splice changes once it leaves the stack for any reason: a
/// spliced spell’s new object is made from its printed definition, carried by
/// `stack::SplicedCards`, on every move from the stack.
pub fn r400_6_move_to_zone(
    mut moves: MessageReader<Resolve<events::MoveToZone>>,
    mut did_moves: MessageWriter<Did<events::MoveToZone>>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    mut timestamp: ResMut<effects::Timestamp>,
    objects: MovingObject<'_, '_>,
    in_zones: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
) {
    let world_since = cards::WorldSince(timestamp.advance());
    for event in moves.read() {
        let Ok((
            definition,
            owner,
            controller,
            has_token,
            has_copy,
            has_card_copy,
            enchanting,
            face_down,
            bestowed,
            prototyped,
            split_cast,
            spliced,
            commander,
        )) = objects.get(event.object)
        else {
            bevy::log::trace!(target: "verdigris::400.6", performed = false, reason = "no object", ?event.object, "move");
            continue;
        };
        if let Some(from) = event.from {
            let Ok(in_zone) = in_zones.get(event.object) else {
                bevy::log::trace!(target: "verdigris::400.6", performed = false, reason = "no in-zone", ?event.object, "move");
                continue;
            };
            if **in_zone != from {
                bevy::log::trace!(target: "verdigris::400.6", performed = false, reason = "from changed", ?event.object, "move");
                continue;
            }
        }
        let from_stack = event.from.is_some_and(|from| zones.contains(STACK, from));
        let definition = printed_when_leaving_stack(spliced, from_stack, definition);
        if zones.contains(BATTLEFIELD, event.to)
            && event.enters_face == Some(magic_vocabulary::terms::Face::Back)
            && !definition.is_double_faced()
        {
            bevy::log::trace!(
                target: "verdigris::712.14a",
                performed = false,
                reason = "not a double-faced card",
                ?event.object,
                "card stays in its current zone"
            );
            continue;
        }
        let (face_down, bestowed, prototyped, split_cast) =
            carried_from_stack(face_down, bestowed, prototyped, split_cast, from_stack);
        strip_stack_only_forms(&mut commands, event.object);
        if zones.contains(BATTLEFIELD, event.to) {
            bevy::log::trace!(target: "verdigris::400.6", performed = true, entering = true, ?event.object, to = ?event.to, counters = ?event.counters, is_entering_tapped = event.is_entering_tapped, "move");
            let entered = zones.enter_battlefield(
                &mut commands,
                event,
                definition,
                *owner,
                controller.map_or(cards::Controller(**owner), |found| *found),
                has_token.then_some(cards::Token),
                enchanting.copied(),
                event.to,
                world_since,
            );
            insert_entered_forms(
                &mut commands,
                entered,
                face_down,
                bestowed,
                prototyped,
                split_cast,
                commander,
            );
        } else {
            bevy::log::trace!(target: "verdigris::400.6", performed = true, entering = false, ?event.object, to = ?event.to, "move");
            let new_object = zones::move_object(
                &mut commands,
                event.object,
                definition.clone(),
                *owner,
                has_token.then_some(cards::Token),
                event.to,
            );
            if event.library_position == Some(magic_vocabulary::terms::LibraryPosition::Top)
                && zones.contains(zones::ZoneName::Library, event.to)
            {
                put_on_top_of_library(&mut commands, event.to, new_object);
            }
            insert_exiled_by(&mut commands, event.object, new_object, event.exiled_by);
            insert_move_counters(
                &mut commands,
                new_object,
                &event.counters,
                commander,
                has_copy,
                has_card_copy,
            );
        }
        did_moves.write(Did((**event).clone()));
        **state_based_actions_performed = true;
    }
}

fn strip_stack_only_forms(commands: &mut Commands, object: Entity) {
    commands
        .entity(object)
        .remove::<(cards::FaceDown, cards::Bestowed, cards::Prototyped)>()
        .remove::<cards::SplitCast>()
        .remove::<stack::SplicedCards>()
        .remove::<stack::TargetsChecked>();
}

fn put_on_top_of_library(commands: &mut Commands, library: Entity, new_object: Entity) {
    commands.queue(move |world: &mut bevy::prelude::World| {
        if let Some(mut contents) = world.get_mut::<zones::ZoneContents>(library)
            && let Some(position) = contents.iter().position(|card| *card == new_object)
        {
            let card = contents.remove(position);
            contents.insert(0, card);
        }
    });
}

fn insert_commander_designation(
    commands: &mut Commands,
    new_object: Entity,
    commander: Option<(
        &cards::Commander,
        Option<&cards::CommanderCastsFromCommandZone>,
    )>,
) {
    if let Some((commander, casts)) = commander {
        commands.entity(new_object).insert(*commander);
        if let Some(casts) = casts {
            commands.entity(new_object).insert(*casts);
        }
    }
}

fn printed_when_leaving_stack<'a>(
    spliced: Option<&'a stack::SplicedCards>,
    from_stack: bool,
    definition: &'a cards::CardDefinition,
) -> &'a cards::CardDefinition {
    spliced.filter(|_| from_stack).map_or(definition, |spliced| &spliced.printed)
}

fn insert_exiled_by(
    commands: &mut Commands,
    old_object: bevy::prelude::Entity,
    new_object: bevy::prelude::Entity,
    link: Option<magic_vocabulary::terms::ExileLink>,
) {
    if let Some(mut link) = link {
        if link.source == old_object {
            link.source = new_object;
        }
        commands.entity(new_object).insert(link);
    }
}

fn insert_copy_markers(
    commands: &mut Commands,
    new_object: Entity,
    has_copy: bool,
    has_card_copy: bool,
) {
    if has_copy {
        commands.entity(new_object).insert(stack::SpellCopy);
    }
    if has_card_copy {
        commands.entity(new_object).insert(stack::CardCopy);
    }
}

fn insert_move_counters(
    commands: &mut Commands,
    new_object: Entity,
    amounts: &[magic_vocabulary::terms::CounterAmount],
    commander: Option<(
        &cards::Commander,
        Option<&cards::CommanderCastsFromCommandZone>,
    )>,
    has_copy: bool,
    has_card_copy: bool,
) {
    insert_commander_designation(commands, new_object, commander);
    insert_copy_markers(commands, new_object, has_copy, has_card_copy);
    let mut held = counters::Counters::default();
    for amount in amounts {
        if let magic_vocabulary::terms::Amount::Fixed(count) = amount.count {
            held.add(amount.kind, count);
        }
    }
    if !held.is_empty() {
        commands.entity(new_object).insert(held);
    }
}

fn carried_from_stack(
    face_down: Option<&cards::FaceDown>,
    bestowed: Option<&cards::Bestowed>,
    prototyped: Option<&cards::Prototyped>,
    split_cast: Option<&cards::SplitCast>,
    from_stack: bool,
) -> (
    Option<cards::FaceDown>,
    Option<cards::Bestowed>,
    Option<cards::Prototyped>,
    Option<cards::SplitCast>,
) {
    (
        face_down.cloned().filter(|_| from_stack),
        bestowed.copied().filter(|_| from_stack),
        prototyped.copied().filter(|_| from_stack),
        split_cast.copied().filter(|_| from_stack),
    )
}
fn insert_entered_forms(
    commands: &mut Commands,
    entered: Entity,
    face_down: Option<cards::FaceDown>,
    bestowed: Option<cards::Bestowed>,
    prototyped: Option<cards::Prototyped>,
    split_cast: Option<cards::SplitCast>,
    commander: Option<(
        &cards::Commander,
        Option<&cards::CommanderCastsFromCommandZone>,
    )>,
) {
    insert_commander_designation(commands, entered, commander);
    if let Some(face_down) = face_down {
        commands.entity(entered).insert(face_down);
    } else {
        commands.entity(entered).remove::<cards::FaceDown>();
    }
    if let Some(bestowed) = bestowed {
        commands.entity(entered).insert(bestowed);
    }
    if let Some(prototyped) = prototyped {
        commands.entity(entered).insert(prototyped);
    }
    if let Some(split_cast) = split_cast {
        commands.entity(entered).insert(split_cast);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::rules;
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

    const GRUUL_GUILDGATE: Card = Card {
        name: TestCardName("Gruul Guildgate"),
        definition: || cards::land("Gruul Guildgate", []).with_enter_tapped(),
    };

    #[test]
    fn a_guildgate_that_enters_tapped_is_tapped_when_it_hits_the_battlefield() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([GRUUL_GUILDGATE]), P2]);
        let [guildgate] = game.player(p1).cards_in(HAND).exactly::<1>(GRUUL_GUILDGATE)?;
        let discarded = events::MoveToZone {
            exiled_by: None,
            object: *guildgate,
            to: game.zone_entity(p1, GRAVEYARD).unwrap(),
            from: Some(game.zone_entity(p1, HAND).unwrap()),
            cause: rules::EventId("701.9a/discard"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        let modifications =
            game.read_rules(|answers, _legal| answers.rules.replacements(&discarded)).unwrap();
        assert!(
            modifications.is_empty(),
            "614.1c: the guildgate's enters-tapped replacement modifies entering the battlefield, not a discard"
        );

        game.play([p1.play_land(guildgate)])?;

        assert!(game.moved(guildgate).to(BATTLEFIELD).of(p1));
        let [guildgate_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRUUL_GUILDGATE)?;
        assert!(game.is_tapped(guildgate_on_battlefield));
        Ok(())
    }

    #[test]
    fn a_permanent_without_an_enters_tapped_restriction_enters_untapped() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;

        game.play([p1.play_land(forest)])?;

        assert!(game.moved(forest).to(BATTLEFIELD).of(p1));
        let [forest_on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        assert!(!game.is_tapped(forest_on_battlefield));
        Ok(())
    }
}
