use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, Query, ResMut};

use crate::Did;
use crate::EXILE;
use crate::cards;
use crate::effects;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 702.62a Suspend is a keyword that represents three abilities. The first is a static
/// ability that functions while the card with suspend is in a player’s hand. The second
/// and third are triggered abilities that function in the exile zone. “Suspend N—[cost]”
/// means “If you could begin to cast this card by putting it onto the stack from your
/// hand, you may pay [cost] and exile it with N time counters on it. This action doesn’t
/// use the stack,” and “At the beginning of your upkeep, if this card is suspended,
/// remove a time counter from it,” and “When the last time counter is removed from this
/// card, if it’s exiled, you may play it without paying its mana cost if able. If you
/// don’t, it remains exiled. If you cast a creature spell this way, it gains haste until
/// you lose control of the spell or the permanent it becomes.”
///
/// # See also
///
/// 603.2. Whenever a game event or game state matches a triggered ability’s trigger
/// event, that ability automatically triggers. The ability doesn’t do anything at this
/// point.
///
/// # Notes
///
/// The upkeep removal is detected by `r603_4_intervening_if`, whose exile branch reads
/// beginning-of-step abilities of exiled cards (a suspended card has no battlefield
/// `TriggeredAtStep` marker; its controller is its owner, 603.3a). This detector reads
/// `Did<RemoveCounters>` for the recipient itself in exile: `r122_3_remove_counters` reads
/// battlefield sources only. Which
/// abilities exist is decided by the keyword (`functions_in(Exile)` on both triggers,
/// the counters condition as the intervening if), not by these detectors.
///
/// The second system ends the haste granted when the spell is cast this way
/// (`it.gain(haste()).until_you_lose_control()`, 702.62a): “you” is the player who cast
/// the spell this way, carried as the duration’s payload (the performer stamps the
/// casting effect’s controller there), so the effect ends the first moment the affected
/// spell or permanent has a controller other than that player. Despawning it — rather than
/// checking the controller when layers read it — is what keeps the haste gone after
/// control later returns.
pub fn r702_62a_suspend() -> ScheduleConfigs<ScheduleSystem> {
    (
        detect_last_time_counter_removed,
        end_haste_when_control_is_lost,
    )
        .chain()
}

fn end_haste_when_control_is_lost(
    mut commands: Commands,
    applied: Query<(Entity, &effects::ContinuousEffect)>,
    controllers: Query<&cards::Controller>,
    left_zones: Query<&zones::LeftZone>,
) {
    for (entity, effect) in applied.iter() {
        let effects::Duration::UntilYouLoseControl(caster) = effect.until else {
            continue;
        };
        if *caster == Entity::PLACEHOLDER {
            continue;
        }
        let mut current = effect.affected;
        for _ in 0..16 {
            let Ok(left) = left_zones.get(current) else {
                break;
            };
            current = **left;
        }
        let Ok(controller) = controllers.get(current) else {
            continue;
        };
        if **controller != caster {
            bevy::log::trace!(
                target: "verdigris::702.62a",
                affected = ?current,
                controller = ?*controller,
                caster = ?caster,
                "702.62a: haste ends, control of the spell or permanent was lost"
            );
            commands.entity(entity).despawn();
        }
    }
}

fn detect_last_time_counter_removed(
    mut removed: MessageReader<Did<events::RemoveCounters>>,
    mut queue: ResMut<stack::TriggerQueue>,
    owners: Query<&cards::Owner>,
    in_zones: Query<&zones::InZone>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for event in removed.read() {
        let recipient = event.recipient;
        let in_exile =
            in_zones.get(recipient).is_ok_and(|zone| answers.zones.contains(EXILE, **zone));
        if !in_exile {
            continue;
        }
        let Some(owner) = owners.get(recipient).ok().map(|owner| **owner) else {
            continue;
        };
        bevy::log::trace!(
            target: "verdigris::603.2",
            recipient = ?recipient,
            owner = ?owner,
            "702.62a: last time counter removed in exile"
        );
        count = count.saturating_add(1);
        queue.push_provided_with_controller(&**event, [recipient], Some(owner), &answers);
    }
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "RemoveCounters",
        count,
        "702.62a detector"
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn suspend_removes_a_time_counter_at_each_upkeep_and_casts_when_the_last_is_removed()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
        game.play([p1.suspend(vision)])?;
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(ANCESTRAL_VISION)?;
        let time_counters = |game: &MockGame| {
            game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(vocabulary::TIME))
        };
        assert_eq!(time_counters(&game), 4);

        for remaining in [3, 2, 1] {
            game.play([p1.end_turn(), p2.end_turn()])?;
            game.play([p2.end_turn(), p1.end_turn()])?;
            game.play([p1.pass_to(turns::Step::Upkeep)])?;
            game.play([p1.pass_priority(), p2.pass_priority()])?;
            assert_eq!(
                time_counters(&game),
                remaining,
                "702.62a: one time counter removed at the beginning of your upkeep"
            );
            assert!(
                game.card(exiled).is_in(EXILE).of(p1),
                "702.62a: still suspended in exile"
            );
        }

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(time_counters(&game), 0, "702.62a: the last time counter");
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.pending_choice().is_some(),
            "702.62a: when the last time counter is removed, you may play it without paying its mana cost"
        );
        game.play([p1.accept()])?;
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        game.tick();
        game.tick();
        assert!(
            game.stack().has(ANCESTRAL_VISION),
            "702.62a: cast without paying its mana cost as the trigger resolves"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.62a: paid nothing"
        );
        let hand_before = game.player(p2).cards_in(HAND).count();

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.player(p2).cards_in(HAND).count(),
            hand_before + 3,
            "702.62a: Ancestral Vision resolved, target player draws three cards"
        );
        let _ = BATTLEFIELD;
        Ok(())
    }

    #[test]
    fn declining_the_suspend_cast_leaves_the_card_exiled_with_no_time_counters() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
        game.play([p1.suspend(vision)])?;
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(ANCESTRAL_VISION)?;

        for _ in 0..4 {
            game.play([p1.end_turn(), p2.end_turn()])?;
            game.play([p2.end_turn(), p1.end_turn()])?;
            game.play([p1.pass_to(turns::Step::Upkeep)])?;
            game.play([p1.pass_priority(), p2.pass_priority()])?;
        }
        assert_eq!(
            game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(vocabulary::TIME)),
            0
        );
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        assert!(game.pending_choice().is_some(), "702.62a: the may is asked");
        game.play([p1.decline()])?;
        game.tick();
        game.tick();
        assert!(
            game.card(exiled).is_in(EXILE).of(p1),
            "702.62a: if you don’t, it remains exiled"
        );
        assert_eq!(
            game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(vocabulary::TIME)),
            0
        );
        Ok(())
    }

    #[test]
    fn a_creature_cast_by_suspend_has_haste_until_its_controller_loses_control() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DURKWOOD_BALOTH]).mana_pool(mana![G]),
            P2.hand([ACT_OF_TREASON]).battlefield([MOUNTAIN, MOUNTAIN, MOUNTAIN]),
        ]);
        let [baloth] = game.player(p1).cards_in(HAND).exactly::<1>(DURKWOOD_BALOTH)?;
        game.play([p1.suspend(baloth)])?;
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(DURKWOOD_BALOTH)?;
        assert_eq!(
            game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(vocabulary::TIME)),
            5
        );

        for _ in 0..5 {
            game.play([p1.end_turn(), p2.end_turn()])?;
            game.play([p2.end_turn(), p1.end_turn()])?;
            game.play([p1.pass_to(turns::Step::Upkeep)])?;
            game.play([p1.pass_priority(), p2.pass_priority()])?;
        }
        assert_eq!(
            game.get::<counters::Counters>(exiled).map_or(0, |held| held.get(vocabulary::TIME)),
            0
        );
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DURKWOOD_BALOTH)?;
        assert_eq!(game.pt(on_battlefield), Some(crate::pt!(5, 5)));

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.play([p1.declare_attackers([on_battlefield])])?;
        assert!(
            game.is_attacking(on_battlefield),
            "702.62a: a creature cast this way gains haste"
        );

        let [treason] = game.player(p2).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [mountain1, mountain2, mountain3] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
        game.play([p1.end_turn()])?;
        for _ in 0..60 {
            let turn = *game.turn();
            if turn.step == turns::Step::PrecombatMain && turn.active == p2.id {
                break;
            }
            game.pass_priority_all()?;
        }
        game.play([p2
            .activate_ability(mountain1.ability())
            .activate_ability(mountain2.ability())
            .activate_ability(mountain3.ability())])?;
        game.play([
            p2.cast(treason).targeting(on_battlefield).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.get::<cards::Controller>(on_battlefield).map(|held| **held),
            Some(p2.id.0),
            "702.62a setup: Act of Treason gave p2 control of the baloth"
        );

        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::PrecombatMain)])?;
        assert_eq!(
            game.get::<cards::Controller>(on_battlefield).map(|held| **held),
            Some(p1.id.0),
            "702.62a setup: control returned to p1"
        );
        let baloth = on_battlefield;
        game.app.world_mut().run_system_once(move |answers: rules::Rules| {
            assert!(
                !answers
                    .characteristics(*baloth, false)
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == crate::keywords::haste().id),
                "702.62a: haste from suspend ends when you lose control of the permanent, even after control returns"
            );
        }).unwrap();
        Ok(())
    }
}
