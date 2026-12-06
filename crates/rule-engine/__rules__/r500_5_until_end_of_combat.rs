use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, Query};

use crate::effects;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

/// 500.5. When a phase or step ends, any effects scheduled to last “until end of” that phase or
/// step expire. When a phase or step begins, any effects scheduled to last “until” that phase or
/// step expire. Effects that last “until end of combat” expire at the end of the combat phase,
/// not at the beginning of the end of combat step. Effects that last “until end of turn” are
/// subject to special rules; see rule 514.2.
///
/// # Notes
///
/// Implemented: effects that last “until end of combat” expire at the end of the combat phase
/// (`PostcombatMain.begins()`), not at the beginning of the end of combat step.
///
/// Not implemented: “When a phase or step ends, any effects scheduled to last “until end of”
/// that phase or step expire. When a phase or step begins, any effects scheduled to last “until”
/// that phase or step expire.” Only `events::ModifyPowerToughness` and `events::GainKeyword` carry
/// a duration (500.5, 611.2a), so other “until end of” moments are not representable yet
/// (report-4b.md, Open questions).
pub fn r500_5_until_end_of_combat() -> ScheduleConfigs<ScheduleSystem> {
    expire_until_end_of_combat_effects.run_if(turns::Step::PostcombatMain.begins())
}

fn expire_until_end_of_combat_effects(
    mut commands: Commands,
    expiring: Query<(Entity, &effects::ContinuousEffect)>,
) {
    for (entity, effect) in expiring.iter() {
        if effect.until == effects::Duration::UntilEndOfCombat {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn until_end_of_combat_effects_expire_when_combat_ends() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([MURK_DWELLERS]), P2]);
        let [dwellers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MURK_DWELLERS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([dwellers]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority_all()?;
        game.pass_priority()?;
        assert_eq!(game.pt(dwellers), Some(pt!(4, 2)));

        game.play([
            p1.pass_to(turns::Step::EndOfCombat),
            p2.pass_to(turns::Step::EndOfCombat),
        ])?;
        assert_eq!(game.pt(dwellers), Some(pt!(4, 2)));

        game.play([
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.pt(dwellers), Some(pt!(2, 2)));
        Ok(())
    }
}
