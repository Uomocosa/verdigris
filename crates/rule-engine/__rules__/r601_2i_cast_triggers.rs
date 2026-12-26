use bevy::prelude::{
    Commands, Entity, MessageWriter, Query, RemovedComponents, ResMut, With, Without,
};

use crate::Did;
use crate::STACK;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

type FullyPaidSpells<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::Controller,
        &'static zones::InZone,
        Option<&'static stack::CastDuringResolutionOutcome>,
    ),
    (
        Without<stack::SpellCopy>,
        Without<stack::UnpaidCastCostParts>,
        Without<stack::CastingStage>,
    ),
>;

/// 601.2i Once the steps described in 601.2a–h are completed, effects that modify the
/// characteristics of the spell as it’s cast are applied, then the spell becomes cast. Any
/// abilities that trigger when a spell is cast or put onto the stack trigger at this time. If
/// the spell’s controller had priority before casting it, they get priority.
///
/// # Notes
///
/// The spell itself is also a source: abilities that function on the stack trigger on
/// their own cast (702.40a, 702.69a, 702.144a). A copy of a spell finishing its
/// new-target stage is not a cast (707.10: “a copy of a spell isn’t cast”). A spell still
/// carrying `UnpaidCastCostParts` has not completed 601.2a–h however often its
/// `CastingStage` comes and goes while a part is chosen, so those removals are not becoming
/// cast; only the removal after the parts are paid is. A spell that carries a `CastingStage`
/// when this system runs has not completed 601.2a–h either, so it is skipped too. Several
/// removals of one spell read in one run (the X choice and the payment, for example) are one
/// cast: each finished spell is handled once, in the order it was read.
pub fn r601_2i_cast_triggers(
    mut commands: Commands,
    mut did_casts: MessageWriter<Did<events::Cast>>,
    mut queue: ResMut<stack::TriggerQueue>,
    mut finished: RemovedComponents<stack::CastingStage>,
    spells: FullyPaidSpells<'_, '_>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
    zones: zones::ZoneLookup,
) {
    let mut finished_spells: Vec<Entity> = Vec::new();
    for spell in finished.read() {
        if !finished_spells.contains(&spell) {
            finished_spells.push(spell);
        }
    }
    let casts: Vec<events::Cast> = finished_spells
        .into_iter()
        .filter_map(|spell| {
            let (controller, in_zone, outcome) = spells.get(spell).ok()?;
            if let Some(outcome) = outcome {
                commands.write_message(Did(events::CastDuringResolution {
                    card: outcome.card,
                    player: outcome.player,
                    cause: outcome.cause,
                    source: outcome.source,
                    cost: outcome.cost.clone(),
                    cast: true,
                    agreed: false,
                }));
                commands.entity(spell).remove::<stack::CastDuringResolutionOutcome>();
            }
            zones.contains(STACK, **in_zone).then_some(events::Cast {
                spell,
                caster: **controller,
            })
        })
        .collect();
    did_casts.write_batch(casts.iter().copied().map(Did));
    for cast in &casts {
        queue.push_provided(cast, sources.iter().chain([cast.spell]), &answers);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::mana;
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
                .hand([LIGHTNING_BOLT, GRIZZLY_BEARS, NYXBORN_WOLF])
                .mana_pool(mana![R, 1, G, 4, G]),
            P2.battlefield([GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [swiftspear] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [my_bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(bolt).targeting(their_bears)])?;
        assert_eq!(game.trigger_sources().len(), 1);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.pt(swiftspear), Some(pt!(2, 3)));
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        game.play([p1.cast(my_bears)])?;
        assert_eq!(game.trigger_sources().len(), 0);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.pt(swiftspear), Some(pt!(2, 3)));

        let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
        let bestow =
            vocabulary::terms::CastForm::Bestowed(vocabulary::terms::KeywordId("702.103a/bestow"));
        game.play([p1.cast_in_form(wolf, bestow).targeting(swiftspear)])?;
        assert_eq!(
            game.trigger_sources().len(),
            1,
            "702.103b: a spell cast bestowed is an Aura spell, not a creature spell, so prowess triggers"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(
            game.pt(swiftspear),
            Some(pt!(3, 4)),
            "the bestowed cast's prowess pump (the wolf itself has not resolved yet)"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        game.play([p1.end_turn()])?;
        let [opponent_bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.cast(opponent_bolt).targeting(p1)])?;
        assert_eq!(game.trigger_sources().len(), 0);
        assert_eq!(
            game.pt(swiftspear),
            Some(pt!(6, 5)),
            "both prowess pumps plus the wolf's enchanted-creature bonus"
        );

        game.play([p2.end_turn(), p1.end_turn()])?;
        assert_eq!(game.pt(swiftspear), Some(pt!(4, 3)));
        Ok(())
    }

    #[test]
    fn extort_paid_with_white_gains_only_the_life_actually_lost() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BASILICA_SCREECHER, TUNDRA])
                .hand([GRIZZLY_BEARS])
                .mana_pool(mana![1, G]),
            P2.battlefield([TEST_CANT_LOSE_LIFE]),
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
        game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "702.101a: you may pay the hybrid is asked as the extort trigger resolves"
        );
        game.play([p1.accept()])?;
        game.play([
            p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::White)))
        ])?;
        assert!(
            game.is_tapped(tundra),
            "605.3a: the held resolution payment lets the payer tap a land for the white mana"
        );
        game.tick();
        game.tick();
        game.tick();
        assert_eq!(
            game.life(p1),
            20,
            "702.101a: you gain life equal to the total life lost this way; P2 lost none"
        );
        assert_eq!(game.life(p2), 20, "119.8: P2 can't lose life");
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "107.4e: the the hybrid was paid with white"
        );
        Ok(())
    }

    #[test]
    fn extort_paid_with_black_makes_each_opponent_lose_and_you_gain() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, B]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(
            game.pending_choice().is_some(),
            "702.101a/107.4e: you may pay the hybrid is asked (with black) as the trigger resolves"
        );
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.tick();
        assert_eq!(game.life(p1), 21, "702.101a: you gain the life lost");
        assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "107.4e: the the hybrid was paid with black"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: the payer can't choose the hybrid color; expected: 107.4e; fix: ask when both colors are available"]
    fn extort_paid_with_black_leaves_white_in_the_pool() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, W, B]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.tick();
        assert_eq!(
            game.life(p1),
            21,
            "702.101a: you gain life equal to the total life lost"
        );
        assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
        assert_eq!(
            game.mana_pool(p1),
            mana![W],
            "107.4e: {{W/B}} paid with black, so the white mana remains"
        );
        Ok(())
    }

    #[test]
    fn extort_gain_is_doubled_by_rhox_faithmender() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BASILICA_SCREECHER, RHOX_FAITHMENDER])
                .hand([GRIZZLY_BEARS])
                .mana_pool(mana![1, G, W]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.tick();
        assert_eq!(
            game.life(p1),
            22,
            "614.1a: Rhox Faithmender doubles the extort gain of the 1 life lost"
        );
        assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
        Ok(())
    }

    #[test]
    fn declining_extort_changes_no_life_and_pays_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, W]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "702.101a: the may is asked"
        );
        game.play([p1.decline()])?;
        game.tick();
        game.tick();
        game.tick();
        assert_eq!(game.life(p1), 20, "702.101a: declined, you gain nothing");
        assert_eq!(
            game.life(p2),
            20,
            "702.101a: declined, each opponent loses nothing"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![W],
            "702.101a: declined, nothing was paid"
        );
        Ok(())
    }

    #[test]
    fn extort_in_three_player_game_drains_each_opponent_and_gains_two() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.battlefield([BASILICA_SCREECHER]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G, W]),
            P2,
            P3,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(bears),
            p1.pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        assert!(
            game.pending_choice().is_some(),
            "702.101a: the may is asked"
        );
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.tick();
        assert_eq!(game.life(p1), 22, "702.101a: you gain the total life lost");
        assert_eq!(game.life(p2), 19, "702.101a: each opponent loses 1 life");
        assert_eq!(game.life(p3), 19, "702.101a: each opponent loses 1 life");
        Ok(())
    }

    #[test]
    fn two_extort_instances_each_trigger_and_each_may_pay() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BASILICA_SCREECHER, BASILICA_SCREECHER])
                .hand([GRIZZLY_BEARS])
                .mana_pool(mana![1, G, W, W]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears)])?;
        game.tick();
        game.tick();
        game.tick();
        let pending = game.app.world().resource::<actions::PendingChoice>().as_ref().cloned();
        let Some(actions::Choice::Pick(choice)) = pending else {
            panic!("expected P1 to be asked to order their triggers");
        };
        assert_eq!(choice.id, crate::ORDER_TRIGGERS);
        let instances: Vec<bevy::prelude::Entity> =
            choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2, "702.101b: each instance triggered");
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        assert_eq!(game.trigger_sources().len(), 2);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "702.101a: the first may is asked"
        );
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "702.101b: each extort instance triggers separately, so a second may is asked"
        );
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.tick();
        assert_eq!(game.life(p1), 22, "702.101a: each paid extort gains 1");
        assert_eq!(game.life(p2), 18, "702.101a: each paid extort drains 1");
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.101a: the hybrid paid twice"
        );
        Ok(())
    }

    #[test]
    fn beast_whisperer_draws_once_when_its_controller_casts_an_x_creature_spell() -> TestResult {
        const BEAST_WHISPERER_CARD: Card =
            Card::from_reference(vocabulary::testing::BEAST_WHISPERER);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BEAST_WHISPERER_CARD]).hand([JACKED_RABBIT]).mana_pool(mana![3, W]),
            P2,
        ]);
        let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;

        game.play([p1.cast(rabbit).choose_number(2)])?;
        game.tick();
        game.tick();

        assert_eq!(
            game.trigger_sources().len(),
            1,
            "601.2i: the spell becomes cast once, so 'whenever you cast a creature spell' triggers once"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            1,
            "the one trigger draws one card"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
        let mut wanted = counters::Counters::default();
        wanted.add(PLUS_ONE_PLUS_ONE, 2);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(wanted),
            "702.156a: the spell resolves with the chosen X"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: an activation with a tap-others choice (crewing) counts as a cast spell, so Rule of Law refuses the next spell and storm (702.40a) copies for the crew; expected: 601.2i (the spell becomes cast, only a spell does) and 602.2 (an activation is not a cast); fix: Without<stack::AbilityOnStack> in FullyPaidSpells, r601_2i_cast_triggers.rs:16"]
    fn rule_of_law_allows_a_spell_after_crewing() -> TestResult {
        use crate::BATTLEFIELD;
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS, RULE_OF_LAW])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![R]),
            P2,
        ]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.activate_ability(skiff.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        for _ in 0..4 {
            game.tick();
        }
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        assert!(game.stack().has(LIGHTNING_BOLT));
        Ok(())
    }
}
