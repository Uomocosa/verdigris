use crate::STACK;
use crate::events;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, With};

use crate::Did;
use crate::Resolve;
use crate::stack;
use crate::zones;
use vocabulary::logic::event::Event;

/// 701.6a To counter a spell or ability means to cancel it, removing it from the stack. It doesn’t
/// resolve and none of its effects occur. A countered spell is put into its owner’s graveyard.
///
/// # See also
///
/// 608.2n As the final part of an instant or sorcery spell’s resolution, the spell is put into its
/// owner’s graveyard. As the final part of an ability’s resolution, the ability is removed from the
/// stack and ceases to exist.
pub fn r701_6a_counter(
    mut countered: MessageReader<Resolve<events::Counter>>,
    mut moves_to_graveyard: zones::MoveAnnouncer,
    mut did_counters: MessageWriter<Did<events::Counter>>,
    mut commands: Commands,
    spells: Query<&zones::InZone>,
    abilities: Query<(), With<stack::AbilityOnStack>>,
    zones: zones::ZoneLookup,
) {
    for event in countered.read() {
        let spell = event.spell;
        let Ok(in_zone) = spells.get(spell) else {
            continue;
        };
        if !zones.contains(STACK, **in_zone) {
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::701.6",
            ?spell,
            is_ability = abilities.get(spell).is_ok(),
            "counter performed"
        );
        if abilities.get(spell).is_ok() {
            commands.entity(spell).despawn();
        } else {
            moves_to_graveyard.to_graveyard(spell, events::Counter::ID);
        }
        did_counters.write(Did(**event));
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{GRAVEYARD, HAND};

    #[test]
    fn cancel_counters_bolt_without_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;

        game.play([p1.cast(bolt).targeting(p2).pass_priority()])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(cancel).targeting(bolt_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 20);
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert!(game.moved(cancel).to(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::Counter>().iter().any(|row| row.arg == *events::Counter::SPELL)
        );
        Ok(())
    }

    #[test]
    fn essence_scatter_counters_a_creature_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2.hand([ESSENCE_SCATTER]).mana_pool(mana![1, U]),
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [scatter] = game.player(p2).cards_in(HAND).exactly::<1>(ESSENCE_SCATTER)?;

        game.play([p1.cast(bears).pass_priority()])?;
        let [bears_on_stack] = game.stack().exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p2.cast(scatter).targeting(bears_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(game.moved(scatter).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn a_countered_spell_that_is_never_buried_does_not_enter_its_owners_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TEST_NEVER_BURIED]).mana_pool(mana![1, G]),
            P2.hand([ESSENCE_SCATTER]).mana_pool(mana![1, U]),
        ]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_NEVER_BURIED)?;
        let [scatter] = game.player(p2).cards_in(HAND).exactly::<1>(ESSENCE_SCATTER)?;

        game.play([p1.cast(spell).pass_priority()])?;
        let [spell_on_stack] = game.stack().exactly::<1>(TEST_NEVER_BURIED)?;
        game.play([
            p2.cast(scatter).targeting(spell_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(!game.card(spell).is_in(GRAVEYARD).of(p1));
        assert!(game.moved(scatter).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn negate_counters_a_noncreature_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.hand([NEGATE]).mana_pool(mana![1, U]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [negate] = game.player(p2).cards_in(HAND).exactly::<1>(NEGATE)?;

        game.play([p1.cast(bolt).targeting(p2).pass_priority()])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(negate).targeting(bolt_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 20);
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert!(game.moved(negate).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn dispel_can_counter_a_cancel_so_the_outer_bolt_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, DISPEL]).mana_pool(mana![R, U]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [dispel] = game.player(p1).cards_in(HAND).exactly::<1>(DISPEL)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;

        game.play([p1.cast(bolt).targeting(p2).pass_priority()])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.cast(cancel).targeting(bolt_on_stack).pass_priority()])?;
        let [cancel_on_stack] = game.stack().exactly::<1>(CANCEL)?;
        game.play([
            p1.cast(dispel).targeting(cancel_on_stack).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(cancel).to(GRAVEYARD).of(p2));
        assert_eq!(game.life(p2), 20);

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 17);
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert!(game.moved(dispel).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn cancelled_cancel_does_not_stop_the_outer_bolt() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, CANCEL]).mana_pool(mana![1, U, U, R]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [p1_cancel] = game.player(p1).cards_in(HAND).exactly::<1>(CANCEL)?;
        let [p2_cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;

        game.play([p1.cast(bolt).targeting(p2).pass_priority()])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.cast(p2_cancel).targeting(bolt_on_stack).pass_priority()])?;
        let [cancel_on_stack] = game.stack().exactly::<1>(CANCEL)?;
        game.play([
            p1.cast(p1_cancel).targeting(cancel_on_stack).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(p2_cancel).to(GRAVEYARD).of(p2));
        assert_eq!(game.life(p2), 20);

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 17);
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert!(game.moved(p1_cancel).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
