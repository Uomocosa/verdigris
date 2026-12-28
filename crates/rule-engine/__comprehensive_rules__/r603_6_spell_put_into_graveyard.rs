use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::GRAVEYARD;
use crate::RESOLUTION_CAUSE;
use crate::STACK;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 603.6. Trigger events that involve objects changing zones are called “zone-change triggers.”
/// Many abilities with zone-change triggers attempt to do something to that object after it
/// changes zones. During resolution, these abilities look for the object in the zone that it
/// moved to. If the object is unable to be found in the zone it went to, the part of the ability
/// attempting to do something to the object will fail to do anything. The ability could be
/// unable to find the object because the object never entered the specified zone, because it
/// left the zone before the ability resolved, or because it is in a zone that is hidden from a
/// player, such as a library or an opponent’s hand. (This rule applies even if the object leaves
/// the zone and returns again before the ability resolves.) The most common zone-change triggers
/// are enters-the-battlefield triggers and leaves-the-battlefield triggers.
///
/// # See also
///
/// 608.2n As the final part of an instant or sorcery spell’s resolution, the spell is put into
/// its owner’s graveyard. As the final part of an ability’s resolution, the ability is removed
/// from the stack and ceases to exist.
///
/// 400.7e Abilities that trigger when an object moves from one zone to another (for example,
/// “When this Aura is put into a graveyard from the battlefield”) can find the new object that
/// it became in the zone it moved to when the ability triggered, if that zone is a public zone.
pub fn r603_6_spell_put_into_graveyard(
    mut moves: MessageReader<Did<events::MoveToZone>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let spells: Vec<events::MoveToZone> = moves
        .read()
        .filter(|moved| {
            moved.cause == RESOLUTION_CAUSE
                && moved.from.is_some_and(|from| answers.zones.contains(STACK, from))
                && answers.zones.contains(GRAVEYARD, moved.to)
        })
        .map(|moved| (**moved).clone())
        .collect();
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "MoveToZone",
        count = spells.len(),
        "spells put into a graveyard during resolution detector"
    );
    for spell in &spells {
        bevy::log::trace!(
            target: "verdigris::603.2",
            object = ?spell.object,
            from = ?spell.from,
            to = ?spell.to,
            "spell put into a graveyard during its resolution"
        );
        queue.push_provided(spell, sources.iter().chain([spell.object]), &answers);
    }
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND};

    #[test]
    fn cry_of_contrition_haunts_and_discards_again_when_the_haunted_creature_dies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CRY_OF_CONTRITION])
                .mana_pool(mana![B])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2.hand([GRIZZLY_BEARS, FOREST, MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B]),
        ]);
        let [cry] = game.player(p1).cards_in(HAND).exactly::<1>(CRY_OF_CONTRITION)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [discarded_bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(HAND).exactly::<1>(FOREST)?;
        let [murder_wolf, murder_bears] = game.player(p2).cards_in(HAND).exactly::<2>(MURDER)?;
        game.play([
            p1.cast(cry).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p2.discard([discarded_bears])])?;
        assert!(game.moved(discarded_bears).to(GRAVEYARD).of(p2));
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.player(p1).cards_in(EXILE).has(CRY_OF_CONTRITION),
            "702.55a: haunt exiles the resolved spell haunting target creature"
        );
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(CRY_OF_CONTRITION));
        game.play([
            p1.pass_priority(),
            p2.cast(murder_wolf).targeting(wolf).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(wolf).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.player(p2).cards_in(HAND).count(),
            2,
            "702.55b: a creature it does not haunt dying discards nothing"
        );
        if game.priority_player() == Some(p1.id) {
            game.pass_priority()?;
        }
        game.play([
            p2.cast(murder_bears).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.moved(forest).to(GRAVEYARD).of(p2),
            "702.55c: when the creature it haunts dies, target player discards a card"
        );
        assert!(game.player(p1).cards_in(EXILE).has(CRY_OF_CONTRITION));
        Ok(())
    }

    #[test]
    fn a_countered_cry_of_contrition_does_not_trigger_haunt() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CRY_OF_CONTRITION]).mana_pool(mana![B]).battlefield([GRIZZLY_BEARS]),
            P2.hand([GRIZZLY_BEARS, CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [cry] = game.player(p1).cards_in(HAND).exactly::<1>(CRY_OF_CONTRITION)?;
        let [discarded_bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(cry).targeting(p2).pass_priority()])?;
        let [cry_on_stack] = game.stack().exactly::<1>(CRY_OF_CONTRITION)?;
        game.play([
            p2.cast(cancel).targeting(cry_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.pass_priority_all()?;
        assert!(
            game.moved(cry).to(GRAVEYARD).of(p1),
            "701.6a: countered spell"
        );
        assert!(
            game.player(p1).cards_in(EXILE).has_no(CRY_OF_CONTRITION),
            "702.55a: put into a graveyard by being countered is not during its resolution"
        );
        assert!(game.player(p2).cards_in(HAND).has(GRIZZLY_BEARS));
        assert_eq!(game.trigger_sources().len(), 0);
        let _ = discarded_bears;
        Ok(())
    }

    #[test]
    fn cry_of_contrition_stays_in_the_graveyard_when_no_creature_can_be_targeted() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CRY_OF_CONTRITION]).mana_pool(mana![B]),
            P2.hand([GRIZZLY_BEARS]),
        ]);
        let [cry] = game.player(p1).cards_in(HAND).exactly::<1>(CRY_OF_CONTRITION)?;
        let [discarded_bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(cry).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority_all()?;
        assert!(game.moved(discarded_bears).to(GRAVEYARD).of(p2));
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(CRY_OF_CONTRITION),
            "603.3d: no legal haunt target, so the ability is removed and the card stays"
        );
        assert!(game.player(p1).cards_in(EXILE).has_no(CRY_OF_CONTRITION));
        assert_eq!(game.trigger_sources().len(), 0);
        Ok(())
    }
}
