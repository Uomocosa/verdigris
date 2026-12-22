use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, With};

use crate::BATTLEFIELD;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

/// 702.26c If a permanent phases in, its status changes to “phased in.” The game once again
/// treats it as though it exists.
///
/// # Notes
///
/// 702.26c sentence 2 ("The game once again treats it as though it exists.") holds by the layer
/// pass rewriting the derived markers once `PhasedOut` is removed; Time and Tide's test proves
/// markers, P/T and counters come back. At the untap step, 502.1 phases in every phased-out
/// permanent that had phased out under the active player's control; this system only performs
/// the status change (702.26b/c chained before 502.3, so it untaps in the same step). An attachment
/// marked `PhasedOutIndirectly` does not phase in by itself (702.26g sentence 3); it phases in
/// here, with its host, in the same pass. A directly phased-out attachment phases in attached if
/// its host is still in the battlefield zone (or that player is still in the game), otherwise
/// unattached (702.26i); dropping `Enchanting` announces no attach event (702.26j). A bestowed
/// Aura phasing in unattached also ceases to be bestowed here (702.103g). 702.26d ("The
/// phasing event doesn’t actually cause a permanent to change zones or control") holds here as in
/// 702.26b: no zone or control change is announced.
pub fn r702_26c_phase_in(
    mut phases: MessageReader<Resolve<events::PhaseIn>>,
    mut did_phases: MessageWriter<Did<events::PhaseIn>>,
    mut commands: Commands,
    phased_out: Query<(), With<cards::PhasedOut>>,
    indirectly: Query<(), With<cards::PhasedOutIndirectly>>,
    attachments: Query<(
        Entity,
        &cards::Enchanting,
        &cards::CardDefinition,
        Option<&cards::Bestowed>,
    )>,
    host_zones: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
    players: players::Players,
    answers: rules::Rules,
) {
    for phase in phases.read() {
        bevy::log::trace!(
            target: "verdigris::702.26c",
            permanent = ?phase.permanent,
            cause = ?phase.cause,
            "phases in"
        );
        if phased_out.get(phase.permanent).is_err() || indirectly.get(phase.permanent).is_ok() {
            continue;
        }
        commands.entity(phase.permanent).remove::<cards::PhasedOut>();
        for (candidate, attached_to, _definition, bestowed) in &attachments {
            if candidate != phase.permanent {
                continue;
            }
            let subtypes = answers.characteristics(candidate, false).subtypes;
            let is_attachment = subtypes.contains(vocabulary::AURA)
                || subtypes.contains(vocabulary::EQUIPMENT)
                || subtypes.contains(vocabulary::FORTIFICATION);
            let host = **attached_to;
            let host_ok = players.as_player(host).is_some()
                || host_zones.get(host).is_ok_and(|zone| zones.contains(BATTLEFIELD, **zone));
            if is_attachment && !host_ok {
                commands.entity(candidate).remove::<cards::Enchanting>();
                if bestowed.is_some() {
                    bevy::log::trace!(
                        target: "verdigris::702.103g",
                        permanent = ?candidate,
                        "bestowed Aura phases in unattached; ceases to be bestowed"
                    );
                    commands.entity(candidate).remove::<cards::Bestowed>();
                }
            }
        }
        let mut hosts: Vec<Entity> = vec![phase.permanent];
        let mut cascade: Vec<Entity> = Vec::new();
        loop {
            let mut grew = false;
            for (candidate, attached_to, _definition, _bestowed) in &attachments {
                if hosts.contains(&**attached_to)
                    && indirectly.get(candidate).is_ok()
                    && !cascade.contains(&candidate)
                {
                    cascade.push(candidate);
                    hosts.push(candidate);
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        for attachment in cascade {
            commands.entity(attachment).remove::<(cards::PhasedOut, cards::PhasedOutIndirectly)>();
            did_phases.write(Did(events::PhaseIn {
                permanent: attachment,
                cause: phase.cause,
            }));
        }
        did_phases.write(Did(**phase));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::cards;
    use crate::counters;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use vocabulary::terms;

    #[test]
    fn time_and_tide_phases_a_creature_back_in_with_everything_it_had() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE, TIME_AND_TIDE, BATTLEGROWTH]).mana_pool(mana![1, U, U, U, G]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [tide] = game.player(p1).cards_in(HAND).exactly::<1>(TIME_AND_TIDE)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(BATTLEGROWTH)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(growth).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(ripple).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(bears), "702.26b status");
        assert_eq!(game.pt(bears), None, "702.26b treated as nonexistent");
        game.play([p1.cast(tide).pass_priority(), p2.pass_priority()])?;
        assert!(!game.has::<cards::PhasedOut>(bears), "702.26c status");
        assert!(
            game.has::<cards::OnBattlefield>(bears),
            "702.26c treated as existing again"
        );
        assert!(
            game.card(bears).is_in(BATTLEFIELD).of(p2),
            "702.26d no zone change"
        );
        assert!(!game.moved(bears).to(GRAVEYARD).of(p2), "702.26d no leaves");
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.26d counters remain through phasing"
        );
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(3, 3)),
            "702.26c P/T restored"
        );
        Ok(())
    }

    #[test]
    fn an_equipment_phased_out_directly_phases_in_attached_to_the_same_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE])
                .mana_pool(mana![2, U])
                .battlefield([BONESPLITTER, GRIZZLY_BEARS]),
            P2,
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        game.play([
            p1.activate_ability(bonesplitter.activated_ability()).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.pt(bears), Some(crate::pt!(4, 2)), "Bonesplitter bonus");
        game.play([
            p1.cast(ripple).targeting(bonesplitter).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.has::<cards::PhasedOut>(bonesplitter),
            "702.26i: phased out directly"
        );
        assert!(
            !game.has::<cards::PhasedOutIndirectly>(bonesplitter),
            "702.26i: directly, not indirectly"
        );
        assert!(
            !game.has::<cards::PhasedOut>(bears),
            "702.26i: the creature stays"
        );
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(2, 2)),
            "702.26i: bonus lost while out"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert!(
            game.has::<cards::PhasedOut>(bonesplitter),
            "still out at the opponent's upkeep"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        assert!(
            !game.has::<cards::PhasedOut>(bonesplitter),
            "502.1: phased in at its controller's untap step"
        );
        assert_eq!(
            game.get::<cards::Enchanting>(bonesplitter),
            Some(cards::Enchanting(*bears)),
            "702.26i: phases in attached to the same creature"
        );
        game.tick();
        game.tick();
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(4, 2)),
            "702.26i: bonus works again"
        );
        Ok(())
    }

    #[test]
    fn a_directly_phased_out_equipment_phases_in_unattached_if_its_creature_has_gone() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE])
                .mana_pool(mana![2, U])
                .battlefield([BONESPLITTER, GRIZZLY_BEARS]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.activate_ability(bonesplitter.activated_ability()).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(ripple).targeting(bonesplitter).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.has::<cards::PhasedOut>(bonesplitter),
            "702.26i: phased out directly"
        );
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1), "host is gone");
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert!(
            game.has::<cards::PhasedOut>(bonesplitter),
            "still out at the opponent's upkeep"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.tick();
        assert!(
            !game.has::<cards::PhasedOut>(bonesplitter),
            "502.1: phased in at its controller's untap step"
        );
        assert!(
            game.card(bonesplitter).is_in(BATTLEFIELD).of(p1),
            "702.26i: unattached Equipment remains on the battlefield"
        );
        assert_eq!(
            game.get::<cards::Enchanting>(bonesplitter),
            None,
            "702.26i: phases in unattached"
        );
        Ok(())
    }

    #[test]
    fn a_bestowed_aura_that_phases_in_unattached_ceases_to_be_bestowed() -> TestResult {
        let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([NYXBORN_WOLF, TEFERIS_PROTECTION]).mana_pool(mana![4, G, 2, W]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
        let [teferi] = game.player(p1).cards_in(HAND).exactly::<1>(TEFERIS_PROTECTION)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast_in_form(wolf, bestow).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
        assert_eq!(
            game.get::<cards::Enchanting>(wolf),
            Some(cards::Enchanting(*bears)),
            "setup: the bestowed wolf is attached to the bears"
        );

        game.play([p1.cast(teferi).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.has::<cards::PhasedOut>(wolf),
            "702.26b: the wolf phased out directly with its controller's other permanents"
        );
        assert!(
            !game.has::<cards::PhasedOutIndirectly>(wolf),
            "702.26b: directly, not indirectly"
        );

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2), "host is gone");
        let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(MURDER)?;
        game.play([p2.arrange_graveyard([bears_buried, murder_buried])])?;

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert!(
            game.has::<cards::PhasedOut>(wolf),
            "still out at the opponent's upkeep"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.tick();
        assert!(
            !game.has::<cards::PhasedOut>(wolf),
            "502.1: phased in at its controller's untap step"
        );
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
        assert_eq!(
            game.get::<cards::Enchanting>(wolf),
            None,
            "702.26i: phases in unattached"
        );
        assert!(
            !game.has::<cards::Bestowed>(wolf),
            "702.103g: it ceased to be bestowed when it phased in unattached"
        );
        assert!(
            game.has::<cards::Creature>(wolf),
            "702.103g: it stays as a creature"
        );
        assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
        Ok(())
    }
}
