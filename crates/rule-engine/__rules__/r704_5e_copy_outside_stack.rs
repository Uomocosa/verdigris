use bevy::prelude::{Commands, Entity, Query, ResMut, With, Without};

use crate::BATTLEFIELD;
use crate::STACK;
use crate::StateBasedActionsPerformed;
use crate::stack;
use crate::zones;

type ZonelessCopy<'w, 's> = Query<
    'w,
    's,
    Entity,
    (
        With<stack::SpellCopy>,
        Without<zones::InZone>,
        Without<zones::LeftZone>,
    ),
>;

/// 704.5e If a copy of a spell is in a zone other than the stack, it ceases to exist. If a copy of
/// a card is in any zone other than the stack or the battlefield, it ceases to exist.
///
/// # Notes
///
/// The engine creates only copies of spells (`stack::SpellCopy`, put on the stack by
/// 707.10); it has no "copy of a card" objects distinct from those, so the second
/// sentence is covered only by leaving a `SpellCopy` on the battlefield alone. A copy
/// of a permanent spell ceases being a copy as it resolves (707.10f, "As that copy
/// resolves, it ceases being a copy of a spell and becomes a token permanent") and
/// today enters the battlefield as a new object without `SpellCopy` (400.6), so no
/// battlefield `SpellCopy` is expected; that half is not modelled as becoming a token.
pub fn r704_5e_copy_outside_stack(
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    copies: Query<(Entity, &zones::InZone), With<stack::SpellCopy>>,
    zoneless_copies: ZonelessCopy<'_, '_>,
    zones: zones::ZoneLookup,
) {
    for (copy, in_zone) in copies.iter() {
        if zones.contains(STACK, **in_zone) || zones.contains(BATTLEFIELD, **in_zone) {
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::704.5e",
            ?copy,
            zone = ?in_zone,
            "704.5e: a copy of a spell outside the stack ceases to exist"
        );
        commands.entity(copy).despawn();
        **state_based_actions_performed = true;
    }
    for copy in &zoneless_copies {
        commands.entity(copy).despawn();
        **state_based_actions_performed = true;
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;
    use crate::{GRAVEYARD, HAND};

    #[test]
    fn a_countered_copy_ceases_to_exist_and_the_original_goes_to_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TRAIN_OF_THOUGHT]).mana_pool(mana![2, U, U]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [train] = game.player(p1).cards_in(HAND).exactly::<1>(TRAIN_OF_THOUGHT)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(train).accept()])?;
        game.play([p1.decline()])?;
        game.pass_priority_all()?;
        let [one, two] = game.stack().exactly::<2>(TRAIN_OF_THOUGHT)?;
        let copy: Entity = [one, two]
            .into_iter()
            .find(|card| game.has::<stack::SpellCopy>(*card))
            .expect("707.10: one of the spells on the stack is the copy")
            .into();
        game.play([p1.pass_priority()])?;
        game.play([
            p2.cast(cancel).targeting(copy).pass_priority(),
            p1.pass_priority(),
        ])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        assert!(
            game.moved(train).to(GRAVEYARD).of(p1),
            "704.5e: the original spell still goes to the graveyard"
        );
        assert_eq!(
            game.player(p1).cards_in(GRAVEYARD).count(),
            1,
            "704.5e: a countered copy is in no zone afterwards"
        );
        assert!(game.player(p1).cards_in(GRAVEYARD).has(TRAIN_OF_THOUGHT));
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            1,
            "704.5e: the original still resolves and draws"
        );
        let burial_record =
            game.get::<zones::LeftZone>(copy).expect("countered copy leaves a record");
        assert!(
            game.app.world().get_entity(*burial_record).is_err(),
            "704.5e: the copy's new object in the graveyard has ceased to exist"
        );
        Ok(())
    }
}
