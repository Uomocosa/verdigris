use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, Query, With, on_message};

use crate::Did;
use crate::GameToBeDeleted;
use crate::cards;
use crate::events;
use crate::turns;

/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its activation
/// cost can’t be activated unless the creature has been under its controller’s control continuously
/// since their most recent turn began. A creature can’t attack unless it has been under its
/// controller’s control continuously since their most recent turn began. This rule is informally
/// called the “summoning sickness” rule.
///
/// # Notes
///
/// `remove_summoning_sickness` queries `With<SummoningSick>` without excluding `PhasedOut`:
/// sickness lifts at the controller's next turn start even if the creature is phased out that
/// turn. Whether that matches 302.6's "has been under its controller’s control continuously
/// since their most recent turn began" against 702.26d's "not under its controller’s control
/// while it’s phased out" is untested while phased out; the marker is retained on the object
/// either way until a turn start removes it.
pub fn r302_6_summoning_sickness() -> ScheduleConfigs<ScheduleSystem> {
    (
        remove_summoning_sickness.run_if(on_message::<turns::TurnStarted>),
        make_gained_permanents_summoning_sick,
    )
        .chain()
}

fn make_gained_permanents_summoning_sick(
    mut commands: Commands,
    mut gained: MessageReader<Did<events::GainControl>>,
) {
    for gain in gained.read() {
        commands.entity(gain.object).insert(cards::SummoningSick);
    }
}

fn remove_summoning_sickness(
    mut commands: Commands,
    game: GameToBeDeleted,
    sick: Query<(Entity, &cards::Controller), With<cards::SummoningSick>>,
) {
    let Some(active_player) = game.active_player() else {
        return;
    };
    for (entity, controller) in &sick {
        if **controller == active_player.id {
            commands.entity(entity).remove::<cards::SummoningSick>();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn summoning_sickness_lifts_at_the_controllers_next_untap() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WALKING_CORPSE])
                .mana_pool(mana![1, B])
                .battlefield([SPHINX_OF_THE_SECOND_SUN]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;

        assert!(game.moved(corpse).to(BATTLEFIELD).of(p1));
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        assert!(game.has::<cards::SummoningSick>(corpse_on_battlefield));

        game.play([p1.end_turn(), p2.end_turn()])?;

        assert_eq!(game.turn().number, 2);
        assert!(game.moved(corpse).to(BATTLEFIELD).of(p1));
        assert!(game.has::<cards::SummoningSick>(corpse_on_battlefield));

        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;

        assert_eq!(game.turn().number, 3);
        assert!(game.moved(corpse).to(BATTLEFIELD).of(p1));
        assert!(!game.has::<cards::SummoningSick>(corpse_on_battlefield));
        Ok(())
    }

    #[test]
    fn a_creature_that_changes_controller_is_summoning_sick_again() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ACT_OF_TREASON]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(treason).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();

        assert!(game.has::<cards::SummoningSick>(bears));
        Ok(())
    }
}
