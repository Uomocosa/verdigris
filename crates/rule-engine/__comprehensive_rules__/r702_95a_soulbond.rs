use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::players;

type PairedCreature<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static cards::PairedWith>,
        Option<&'static cards::Controller>,
    ),
    (With<cards::Creature>, With<cards::OnBattlefield>),
>;

/// 702.95a Soulbond is a keyword that represents two triggered abilities. “Soulbond” means “When
/// this creature enters, if you control both this creature and another creature and both are
/// unpaired, you may pair this creature with another unpaired creature you control for as long as
/// both remain creatures on the battlefield under your control” and “Whenever another creature you
/// control enters, if you control both that creature and this one and both are unpaired, you may
/// pair that creature with this creature for as long as both remain creatures on the battlefield
/// under your control.”
///
/// # See also
///
/// 702.95b A creature becomes “paired” with another as the result of a soulbond ability.
/// Abilities may refer to a paired creature, the creature another creature is paired with, or
/// whether a creature is paired. An “unpaired” creature is one that is not paired.
///
/// 702.95c When the soulbond ability resolves, if either object that would be paired is no longer
/// a creature, no longer on the battlefield, or no longer under the control of the player who
/// controls the soulbond ability, neither object becomes paired.
///
/// 702.95d A creature can be paired with only one other creature.
///
/// # Notes
///
/// 702.95e ends the pair (`r702_95e_paired_creature_becomes_unpaired`). Pairing is its own
/// state (`PairedWith`, 702.95b), not a linked ability (607): no `LinkedObjects` entry and no
/// designation beside it.
pub fn r702_95a_soulbond() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::Pair>::resolved_by(make_pair).chain()
}

fn make_pair(
    mut pairing: MessageReader<Resolve<events::Pair>>,
    mut did: MessageWriter<Did<events::Pair>>,
    mut commands: Commands,
    creatures: PairedCreature<'_, '_>,
) {
    for event in pairing.read() {
        bevy::log::trace!(
            target: "verdigris::702.95a",
            object = ?event.object,
            partner = ?event.partner,
            player = ?event.player,
            "pairing two creatures as a soulbond ability resolves"
        );
        if event.object == event.partner
            || !can_be_paired(event.object, event.player, &creatures)
            || !can_be_paired(event.partner, event.player, &creatures)
        {
            bevy::log::debug!(
                target: "verdigris::702.95c",
                object = ?event.object,
                partner = ?event.partner,
                player = ?event.player,
                "neither object becomes paired"
            );
            continue;
        }
        commands.entity(event.object).insert(cards::PairedWith {
            partner: event.partner,
            by: event.player,
        });
        commands.entity(event.partner).insert(cards::PairedWith {
            partner: event.object,
            by: event.player,
        });
        did.write(Did(**event));
    }
}

fn can_be_paired(
    creature: Entity,
    player: players::PlayerId,
    creatures: &PairedCreature<'_, '_>,
) -> bool {
    creatures.get(creature).is_ok_and(|(paired, controller)| {
        paired.is_none() && controller.is_some_and(|controller| **controller == player)
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn silverheart_entering_pairs_with_another_unpaired_creature_and_each_gets_plus_four_plus_four()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WOLFIR_SILVERHEART])
                .mana_pool(mana![3, G, G])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [wolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [watchwolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.play([p1.cast(wolf_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p1.choose([bears])])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(8, 8)));
        assert_eq!(game.pt(bears), Some(crate::pt!(6, 6)));
        assert_eq!(game.pt(watchwolf), Some(crate::pt!(3, 3)));
        assert_eq!(
            game.get::<cards::PairedWith>(wolf).map(|with| with.partner),
            Some(Entity::from(bears))
        );
        assert_eq!(
            game.get::<cards::PairedWith>(bears).map(|with| with.partner),
            Some(Entity::from(wolf))
        );
        Ok(())
    }

    #[test]
    fn another_creature_entering_pairs_with_an_unpaired_silverheart() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]).battlefield([WOLFIR_SILVERHEART]),
            P2,
        ]);
        let [bears_card] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        game.play([p1.cast(bears_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(8, 8)));
        assert_eq!(game.pt(bears), Some(crate::pt!(6, 6)));
        Ok(())
    }

    #[test]
    fn entering_soulbond_creature_paired_by_another_soulbond_trigger_does_nothing_on_resolution()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WOLFIR_SILVERHEART]).mana_pool(mana![3, G, G]).battlefield([
                WOLFIR_SILVERHEART,
                GRIZZLY_BEARS,
                WATCHWOLF,
            ]),
            P2,
        ]);
        let [wolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [wolfir_a] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [watchwolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.play([p1.cast(wolf_card).pass_priority(), p2.pass_priority()])?;
        let wolves = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(WOLFIR_SILVERHEART)?;
        let wolfir_b = if Entity::from(wolves[0]) == Entity::from(wolfir_a) {
            wolves[1]
        } else {
            wolves[0]
        };
        let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
            panic!("702.95a: expected P1 to order the two soulbond triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2);
        let instance_of = |source: Entity| {
            instances
                .iter()
                .copied()
                .find(|instance| {
                    game.get::<stack::PendingTrigger>(*instance)
                        .is_some_and(|trigger| trigger.source == source)
                })
                .unwrap()
        };
        let a_instance = instance_of(wolfir_a.into());
        let b_instance = instance_of(wolfir_b.into());
        game.play([p1.order_triggers([b_instance, a_instance])])?;
        assert_eq!(
            game.trigger_sources(),
            vec![Entity::from(wolfir_b), Entity::from(wolfir_a)],
            "702.95a/603.3b: A\'s trigger is on top and resolves first"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        assert_eq!(
            game.get::<cards::PairedWith>(wolfir_a).map(|with| with.partner),
            Some(Entity::from(wolfir_b)),
            "702.95a: A paired with the entering B"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_none(),
            "603.4: B is now paired, so its first trigger does nothing on resolution, without asking"
        );
        assert_eq!(game.stack().count(), 0);
        assert_eq!(game.pt(wolfir_a), Some(crate::pt!(12, 12)));
        assert_eq!(game.pt(wolfir_b), Some(crate::pt!(12, 12)));
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        assert_eq!(game.pt(watchwolf), Some(crate::pt!(3, 3)));
        assert!(game.get::<cards::PairedWith>(bears).is_none());
        assert!(game.get::<cards::PairedWith>(watchwolf).is_none());
        Ok(())
    }

    #[test]
    fn a_soulbond_creature_entering_with_no_other_unpaired_creature_does_not_trigger() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WOLFIR_SILVERHEART, GRIZZLY_BEARS])
                .mana_pool(mana![4, G, G, G])
                .battlefield([WOLFIR_SILVERHEART]),
            P2,
        ]);
        let [bears_card] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [wolfir_a] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        game.play([p1.cast(bears_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.get::<cards::PairedWith>(wolfir_a).map(|with| with.partner),
            Some(Entity::from(bears)),
            "702.95a: A is paired with the bears"
        );
        game.play([p1.cast(wolf_card).pass_priority(), p2.pass_priority()])?;
        let wolves = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(WOLFIR_SILVERHEART)?;
        let wolfir_b = if Entity::from(wolves[0]) == Entity::from(wolfir_a) {
            wolves[1]
        } else {
            wolves[0]
        };
        assert_eq!(
            game.trigger_sources(),
            Vec::<Entity>::new(),
            "702.95a/603.4: B enters unpaired but every other creature is paired, so no trigger"
        );
        assert!(game.pending_choice().is_none());
        assert_eq!(game.stack().count(), 0);
        assert!(game.get::<cards::PairedWith>(wolfir_b).is_none());
        assert_eq!(game.pt(wolfir_b), Some(crate::pt!(4, 4)));
        Ok(())
    }

    #[test]
    fn zoetic_cavern_cast_face_down_pairs_then_turning_it_face_up_ends_the_pair() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3, 2]).battlefield([WOLFIR_SILVERHEART]),
            P2,
        ]);
        let [cavern_card] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        game.play([
            p1.cast_in_form(cavern_card, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        let [cavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZOETIC_CAVERN)?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(8, 8)));
        assert_eq!(
            game.pt(cavern),
            Some(crate::pt!(6, 6)),
            "708.4: a face-down creature"
        );
        assert_eq!(
            game.get::<cards::PairedWith>(cavern).map(|with| with.partner),
            Some(Entity::from(wolf)),
            "702.95a: the face-down creature pairs"
        );
        game.play([p1.turn_face_up(cavern)])?;
        assert!(
            !game.has::<cards::FaceDown>(cavern),
            "702.37e: face up, a land again"
        );
        assert_eq!(game.pt(cavern), None, "702.95e: it stops being a creature");
        assert!(
            game.get::<cards::PairedWith>(cavern).is_none(),
            "702.95e: the pair ends"
        );
        assert!(
            game.get::<cards::PairedWith>(wolf).is_none(),
            "702.95e: both become unpaired"
        );
        assert_eq!(game.pt(wolf), Some(crate::pt!(4, 4)));
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "the morph and turn-face-up costs were paid"
        );
        Ok(())
    }

    #[test]
    fn declining_the_may_pairs_nobody() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WOLFIR_SILVERHEART]).mana_pool(mana![3, G, G]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [wolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(wolf_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(4, 4)));
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        Ok(())
    }

    #[test]
    fn the_partner_leaving_in_response_means_nobody_is_paired() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WOLFIR_SILVERHEART]).mana_pool(mana![3, G, G]).battlefield([GRIZZLY_BEARS]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [wolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(wolf_card).pass_priority(), p2.pass_priority()])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(4, 4)));
        assert!(game.get::<cards::PairedWith>(wolf).is_none());
        assert!(
            game.pending_choice().is_none(),
            "702.95c: with the only other creature gone, the soulbond ability does nothing on resolution"
        );
        Ok(())
    }

    #[test]
    fn nearheath_pilgrim_paired_creatures_have_lifelink() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([NEARHEATH_PILGRIM]).mana_pool(mana![1, W]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [pilgrim_card] = game.player(p1).cards_in(HAND).exactly::<1>(NEARHEATH_PILGRIM)?;
        game.play([p1.cast(pilgrim_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 18);
        assert_eq!(game.life(p1), 22);
        Ok(())
    }
}
