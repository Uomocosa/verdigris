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
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};
    use bevy::prelude::Entity;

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
}
