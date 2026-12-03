use crate::events;
use bevy::prelude::{Commands, Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::cards;
use crate::damage;
use crate::rules;

const CAUSE: rules::EventId = rules::EventId("704.5h/deathtouch-damage");

/// 704.5h If a creature has toughness greater than 0, and it’s been dealt damage by a source with
/// deathtouch since the last time state-based actions were checked, that creature is destroyed.
/// Regeneration can replace this event.
pub fn r704_5h_deathtouch_damage(
    mut destructions: MessageWriter<Attempt<events::Destroy>>,
    mut commands: Commands,
    cards: Query<
        (Entity, &cards::EffectivePT, &damage::DealtByDeathtouch),
        With<cards::OnBattlefield>,
    >,
    marked: Query<Entity, With<damage::DealtByDeathtouch>>,
) {
    for creature in marked.iter() {
        commands.entity(creature).remove::<damage::DealtByDeathtouch>();
    }
    for (creature, effective, _) in cards.iter() {
        if effective.toughness > 0 {
            destructions.write(Attempt(events::Destroy {
                permanent: creature,
                cause: CAUSE,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn unblocked_deathtouch_attacker_still_deals_combat_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.player(p2).life(), 19);
        Ok(())
    }

    #[test]
    fn deathtouch_damage_destroys_a_larger_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, rats)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(rats).to(GRAVEYARD).of(p1));
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn deathtouch_damage_does_not_destroy_indestructible() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([DARKSTEEL_MYR]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(myr, rats)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(rats).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(myr).is_in(BATTLEFIELD).of(p2));
        Ok(())
    }

    #[test]
    fn non_deathtouch_damage_does_not_destroy_a_two_two() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WALKING_CORPSE]),
            P2.battlefield([GRIZZLY_BEARS, FOREST]).hand([GIANT_GROWTH]),
        ]);
        let [corpse] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [growth] = game.player(p2).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([corpse]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, corpse)])])?;
        game.play([
            p2.activate_ability(forest.ability()).cast(growth).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(corpse).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn deathtouch_from_a_dead_source_uses_last_known_information() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([PERILOUS_MYR]).hand([BLADEBRAND]).mana_pool(mana![1, B]),
            P2.battlefield([GIANT_SPIDER]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        let [bladebrand] = game.player(p1).cards_in(HAND).exactly::<1>(BLADEBRAND)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.cast(bladebrand).targeting(myr).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(myr).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(myr).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority()])?;
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([spider.into(), *p1, *p2]))
        );
        game.play([TestPlayerActions::of(p1).targeting(spider)])?;
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.moved(spider).to(GRAVEYARD).of(p2));

        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([PERILOUS_MYR]),
                P2.active().battlefield([GIANT_SPIDER]).hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(myr).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(myr).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority()])?;
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([spider.into(), *p1, *p2]))
        );
        game.play([TestPlayerActions::of(p1).targeting(spider)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.card(spider).is_in(BATTLEFIELD).of(p2));
        assert_eq!(game.damage(spider), 2);
        Ok(())
    }
}
