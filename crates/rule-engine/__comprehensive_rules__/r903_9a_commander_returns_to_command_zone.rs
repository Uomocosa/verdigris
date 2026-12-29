use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query};

use crate::COMMANDER_RETURN;
use crate::COMMANDER_RETURN_ASKED;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::cards;
use crate::players;
use crate::rules;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("903.9a/commander-return");

/// 903.9a If a commander is in a graveyard or in exile and that object was put into that zone
/// since the last time state-based actions were checked, its owner may put it into the command
/// zone. This is a state-based action. See rule 704.
///
/// # Notes
///
/// Like the legend rule (704.5j), the ask polls state in the state-based-actions set: a
/// commander in a graveyard or exile that has not been asked about since it entered that zone
/// (the `COMMANDER_RETURN_ASKED` designation, dropped by the next zone change) is asked about
/// once. While the pick is open nobody has priority, so the commander returns before any
/// player receives priority after entering that zone, as a state-based action would.
///
/// # See also
///
/// 903.9b If a commander would be put into its owner’s hand or library from anywhere, its owner
/// may put it into the command zone instead. This replacement effect may apply more than once to
/// the same event. This is an exception to rule 614.5.
pub fn r903_9a_commander_returns_to_command_zone() -> ScheduleConfigs<ScheduleSystem> {
    (
        ask_about_commanders,
        put_chosen_commanders_into_command_zone,
    )
        .chain()
}

fn ask_about_commanders(
    mut asks: MessageWriter<actions::Ask>,
    mut commands: bevy::prelude::Commands,
    zones_lookup: zones::ZoneLookup,
    commanders: Query<
        (
            Entity,
            &cards::Owner,
            &zones::InZone,
            Option<&cards::Designations>,
        ),
        bevy::prelude::With<cards::Commander>,
    >,
) {
    for (commander, owner, in_zone, designations) in commanders.iter() {
        if designations.is_some_and(|held| held.contains(COMMANDER_RETURN_ASKED)) {
            continue;
        }
        let Ok((_, zone_name, _)) = zones_lookup.get(**in_zone) else {
            continue;
        };
        if !matches!(
            *zone_name,
            zones::ZoneName::Graveyard | zones::ZoneName::Exile
        ) {
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::903.9a",
            object = ?commander,
            owner = ?**owner,
            ?zone_name,
            "a commander is in a graveyard or exile; its owner may put it into the command zone"
        );
        let mut held = designations.cloned().unwrap_or_default();
        held.insert(COMMANDER_RETURN_ASKED);
        commands.entity(commander).insert(held);
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: COMMANDER_RETURN,
            player: players::PlayerId(***owner),
            source: Some(commander),
            among: actions::Candidates::Fixed(std::iter::once(commander).collect()),
            count: actions::Count::up_to(1),
            ordered: false,
        })));
    }
}

fn put_chosen_commanders_into_command_zone(
    mut answers: MessageReader<actions::Answered>,
    mut moves: zones::MoveAnnouncer,
    mut performed: bevy::prelude::ResMut<StateBasedActionsPerformed>,
    commanders: Query<Entity, bevy::prelude::With<cards::Commander>>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != COMMANDER_RETURN {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        for commander in chosen {
            if commanders.get(*commander).is_err() {
                continue;
            }
            moves.to_command_zone(*commander, CAUSE);
            **performed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::COMMAND_ZONE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn a_destroyed_commander_may_return_to_the_command_zone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS]).mana_pool(mana![2, G]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(commander).pass_priority(),
        ])?;
        game.play([p1.pass_priority()])?;
        let [buried_commander] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(
            game.pending_choice().is_some(),
            "903.9a: choosing whether the commander returns opens before anyone receives priority, got {:?}",
            game.pending_choice()
        );

        game.play([p1.choose([buried_commander])])?;

        assert!(
            game.moved(buried_commander).to(COMMAND_ZONE).of(p1),
            "903.9a: its owner may put it into the command zone"
        );
        let [returned] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(
            game.has::<cards::Commander>(*returned),
            "903.3: the card retains its designation as a commander"
        );
        Ok(())
    }

    #[test]
    fn a_destroyed_commander_may_stay_in_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS]).mana_pool(mana![2, G]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(commander).pass_priority(),
        ])?;
        game.play([p1.pass_priority()])?;
        let [buried_commander] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.choose([])])?;

        assert!(
            game.card(buried_commander).is_in(GRAVEYARD).of(p1),
            "903.9a: its owner may put it into the command zone — and may decline"
        );
        Ok(())
    }
}
