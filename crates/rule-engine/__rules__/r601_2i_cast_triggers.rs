use bevy::prelude::{Entity, MessageWriter, Query, RemovedComponents, ResMut, With};

use crate::Did;
use crate::STACK;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 601.2i Once the steps described in 601.2a–h are completed, effects that modify the
/// characteristics of the spell as it’s cast are applied, then the spell becomes cast. Any
/// abilities that trigger when a spell is cast or put onto the stack trigger at this time. If
/// the spell’s controller had priority before casting it, they get priority.
pub fn r601_2i_cast_triggers(
    mut did_casts: MessageWriter<Did<events::Cast>>,
    mut queue: ResMut<stack::TriggerQueue>,
    mut finished: RemovedComponents<stack::CastingStage>,
    spells: Query<(&cards::Controller, &zones::InZone)>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
    zones: zones::ZoneLookup,
) {
    let casts: Vec<events::Cast> = finished
        .read()
        .filter_map(|spell| {
            let (controller, in_zone) = spells.get(spell).ok()?;
            zones.contains(STACK, **in_zone).then_some(events::Cast {
                spell,
                caster: **controller,
            })
        })
        .collect();
    did_casts.write_batch(casts.iter().copied().map(Did));
    for cast in &casts {
        queue.push_provided(cast, sources.iter(), &answers);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::players;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn enchantresss_presence_draws_when_its_controller_casts_an_enchantment_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ENCHANTRESS_PRESENCE, GRIZZLY_BEARS])
                .hand([HOLY_STRENGTH])
                .mana_pool(mana![W]),
            P2,
        ]);
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(strength).targeting(bears)])?;

        assert!(game.stack().has_trigger(ENCHANTRESS_PRESENCE.trigger()));
        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
        Ok(())
    }

    #[test]
    fn enchantresss_presence_does_not_trigger_for_an_opponents_enchantment_spell() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([ENCHANTRESS_PRESENCE]),
                P2.active().battlefield([GRIZZLY_BEARS]).hand([HOLY_STRENGTH]).mana_pool(mana![W]),
            ]);
        let [strength] = game.player(p2).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p2.cast(strength).targeting(bears)])?;

        assert!(game.stack().has(HOLY_STRENGTH));
        assert_eq!(game.trigger_sources().len(), 0);
        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);
        Ok(())
    }

    #[test]
    fn enchantresss_presence_does_not_trigger_for_a_non_enchantment_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ENCHANTRESS_PRESENCE]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(bolt).targeting(p2)])?;

        assert!(game.stack().has(LIGHTNING_BOLT));
        assert_eq!(game.trigger_sources().len(), 0);
        Ok(())
    }

    #[test]
    fn enchantresss_presence_does_not_trigger_when_payment_fails() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ENCHANTRESS_PRESENCE, GRIZZLY_BEARS]).hand([HOLY_STRENGTH]),
            P2,
        ]);
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        let error = game.play([p1.cast(strength).targeting(bears)]).unwrap_err();
        assert!(matches!(
            error.rejection(),
            Some(actions::Rejected::CannotPay { .. })
        ));
        assert_eq!(game.trigger_sources().len(), 0);
        assert!(game.player(p1).cards_in(HAND).has(HOLY_STRENGTH));
        Ok(())
    }

    #[test]
    fn prowess_pumps_until_end_of_turn_when_its_controller_casts_a_noncreature_spell() -> TestResult
    {
        const MONASTERY_SWIFTSPEAR: Card =
            Card::from_reference(vocabulary::testing::MONASTERY_SWIFTSPEAR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MONASTERY_SWIFTSPEAR])
                .hand([LIGHTNING_BOLT, GRIZZLY_BEARS])
                .mana_pool(mana![R, 1, G]),
            P2.battlefield([GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [swiftspear] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [my_bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(bolt).targeting(their_bears)])?;
        assert_eq!(game.trigger_sources().len(), 1);
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.assert_cast_trigger_parity(events::Cast {
            spell: *bolt_on_stack,
            caster: players::PlayerId(*p1),
        });
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.pt(swiftspear), Some(pt!(2, 3)));
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        game.play([p1.cast(my_bears)])?;
        assert_eq!(game.trigger_sources().len(), 0);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.pt(swiftspear), Some(pt!(2, 3)));

        game.play([p1.end_turn()])?;
        let [opponent_bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.cast(opponent_bolt).targeting(p1)])?;
        assert_eq!(game.trigger_sources().len(), 0);
        assert_eq!(game.pt(swiftspear), Some(pt!(2, 3)));
        let [opponent_bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.assert_cast_trigger_parity(events::Cast {
            spell: *opponent_bolt_on_stack,
            caster: players::PlayerId(*p2),
        });

        game.play([p2.end_turn(), p1.end_turn()])?;
        assert_eq!(game.pt(swiftspear), Some(pt!(1, 2)));
        Ok(())
    }
}
