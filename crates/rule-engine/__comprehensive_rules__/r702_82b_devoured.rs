use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, MessageReader, MessageWriter};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;

/// 702.82b Some objects have abilities that refer to the number of creatures the permanent
/// devoured. “It devoured” means “sacrificed as a result of its devour ability as it entered the
/// battlefield.”
pub fn r702_82b_devoured() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::Devour>::resolved_by(devoured).chain()
}

fn devoured(
    mut devouring: MessageReader<Resolve<events::Devour>>,
    mut did: MessageWriter<Did<events::Devour>>,
    mut commands: Commands,
) {
    for event in devouring.read() {
        commands.entity(event.object).insert(cards::Devoured(event.count));
        did.write(Did(**event));
    }
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn devour_sacrificing_a_creature_enters_with_a_counter_per_creature() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;
        use crate::HAND;
        use crate::PLUS_ONE_PLUS_ONE;
        use crate::counters;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, SKY_SKIFF])
                .hand([GORGER_WURM, CAPRICHROME])
                .mana_pool(mana![3, 3, R, G, W]),
            P2,
        ]);
        let [wurm] = game.player(p1).cards_in(HAND).exactly::<1>(GORGER_WURM)?;
        let [devourer] = game.player(p1).cards_in(HAND).exactly::<1>(CAPRICHROME)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        game.play([p1.cast(wurm).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose creatures to devour");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.id, actions::ChoiceId("702.82a/devour"));
        game.play([p1.sacrifice([bears])])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GORGER_WURM)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert_eq!(
            game.get::<vocabulary::logic::Devoured>(entered),
            Some(vocabulary::logic::Devoured(1))
        );
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));

        game.play([p1.cast(devourer).pass_priority(), p2.pass_priority()])?;
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose artifacts to devour");
        };
        assert_eq!(choice.id, actions::ChoiceId("702.82a/devour"));
        assert!(
            matches!(choice.among, actions::Candidates::Matching { .. }),
            "devour quality picks are Matching: {:?}",
            choice.among
        );
        game.play([p1.sacrifice([skiff])])?;
        assert_eq!(game.last_rejection().cloned(), None);
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert!(game.moved(skiff).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
