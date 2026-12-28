use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, Without};

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::rules;

/// 702.26b If a permanent phases out, its status changes to “phased out.” Except for rules and
/// effects that specifically mention phased-out permanents, a phased-out permanent is treated as
/// though it does not exist. It can’t affect or be affected by anything else in the game. A
/// permanent that phases out is removed from combat. (See rule 506.4.)
///
/// # Notes
///
/// Sentences 2-4 are implemented by gating the derived markers in `write_markers` (no
/// `OnBattlefield`/`Creature`/`EffectivePT`/`TriggeredAtStep` while phased out), by the layer
/// pass skipping continuous effects to and from a phased-out permanent, and by this resolver
/// clearing its combat components in the same pass it phases out (506.4 is immediate);
/// `r506_4` still clears the leaves/gain-control cases, ordered before the combat-damage group.
/// 702.26f sentence 2 ("effects with “for as long as” durations that track that permanent (see rule
/// 611.2b) end when that permanent phases out") is J18.6: no duration in `terms::Duration` tracks
/// an object. 702.26g attachments phase out here with their host, marked `PhasedOutIndirectly`,
/// so they phase in only along with their host; the `Enchanting` link is kept, so no attach
/// event is announced (702.26j). 702.26h (“If an object would simultaneously phase out directly
/// and indirectly, it just phases out indirectly.”) holds within one batch of phase-outs: the
/// `phased_in` query still shows the pre-batch state while this system runs, so an attachment
/// phasing out directly in the same batch is marked indirect whatever the order, while one that
/// was already phased out before the batch is left directly phased out and phases in by itself
/// (702.26i). 702.26k ("Phased-out permanents owned by a player who
/// leaves the game also leave the game.") is J18.6. 702.26d is implemented here only insofar as no
/// zone or control change is announced and no marker other than `PhasedOut` is touched, so
/// counters, damage and the object's identity stay; tokens continuing to exist (702.26d "Tokens
/// continue to exist on the battlefield while phased out.") has no token-with-phasing test yet.
/// The controller at this moment is recorded on `PhasedOut` (502.1: "all phased-out permanents
/// that the active player controlled when they phased out phase in"), because a control-changing
/// effect can end while the permanent is phased out. "Batch" for 702.26h means one drain of this
/// system: pending `Commands` make `phased_in` show the pre-batch state within a drain, so
/// direct+indirect in one batch is order-independent, while two resolutions in different drains
/// are not simultaneous; no path found splits one resolution across drains, and effects the CR
/// would call simultaneous landing in different drains would make 702.26h order-dependent
/// (recorded, not fixed). Payment-time rechecks (`tap_others_still_payable`, the direct `Tapped`
/// inserts in `pay_cast_cost_parts`/`r601_2h_pay`) do not test `PhasedOut`, but every candidate
/// path reaches them only through `permanent()` (`has::<OnBattlefield>()`, absent while phased
/// out), and choice→pay is one synchronous process with no priority window in between, so a
/// permanent cannot phase out in between in any reachable line of play (recorded, not fixed).
/// 702.26k ("Phased-out permanents owned by a player who leaves the game also leave the game.")
/// and 702.26n ("In a multiplayer game, game rules may cause a phased-out permanent to leave the
/// game or to be exiled once a player leaves the game.") are J18.6, including this gap: an
/// Aura/Equipment that phased out indirectly with a host owned by a player who leaves stays
/// `PhasedOutIndirectly` with a dangling `Enchanting` link forever — its host is gone, the
/// 704.5m/704.5n guards skip it while phased, and 702.26c refuses a by-itself phase-in.
pub fn r702_26b_phase_out(
    mut phases: MessageReader<Resolve<events::PhaseOut>>,
    mut did_phases: MessageWriter<Did<events::PhaseOut>>,
    mut commands: Commands,
    phased_in: Query<(), Without<cards::PhasedOut>>,
    attachments: Query<(Entity, &cards::Enchanting, &cards::CardDefinition)>,
    controllers: Query<&cards::Controller>,
    entered_under: Query<&cards::EnteredUnder>,
    answers: rules::Rules,
) {
    let recorded = |permanent: Entity| {
        controllers
            .get(permanent)
            .ok()
            .map(|controller| **controller)
            .or_else(|| entered_under.get(permanent).ok().map(|under| **under))
    };
    for phase in phases.read() {
        bevy::log::trace!(
            target: "verdigris::702.26b",
            permanent = ?phase.permanent,
            cause = ?phase.cause,
            "phases out"
        );
        if phased_in.get(phase.permanent).is_err() {
            continue;
        }
        let Some(recorded_controller) = recorded(phase.permanent) else {
            continue;
        };
        commands.entity(phase.permanent).insert(cards::PhasedOut(recorded_controller));
        let mut hosts: Vec<Entity> = vec![phase.permanent];
        let mut indirect: Vec<Entity> = Vec::new();
        loop {
            let mut grew = false;
            for (candidate, attached_to, _definition) in &attachments {
                let subtypes = answers.characteristics(candidate, false).subtypes;
                let is_attachment = subtypes.contains(vocabulary::AURA)
                    || subtypes.contains(vocabulary::EQUIPMENT)
                    || subtypes.contains(vocabulary::FORTIFICATION);
                if is_attachment
                    && hosts.contains(&**attached_to)
                    && phased_in.get(candidate).is_ok()
                    && !indirect.contains(&candidate)
                {
                    indirect.push(candidate);
                    hosts.push(candidate);
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        for attachment in indirect {
            if let Some(controller) = recorded(attachment) {
                commands
                    .entity(attachment)
                    .insert((cards::PhasedOut(controller), cards::PhasedOutIndirectly));
            }
        }
        commands.entity(phase.permanent).remove::<(
            cards::Attacking,
            cards::Blocking,
            cards::Blocked,
            cards::HadFirstStrikeAsDamageBegan,
        )>();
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
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn reality_ripple_phases_out_a_creature_without_moving_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([
                REALITY_RIPPLE,
                BATTLEGROWTH,
                BATTLEGROWTH,
                LIGHTNING_BOLT,
                MURDER,
            ])
            .mana_pool(mana![2, U, R, G, G, B, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [growth_1, growth_2] = game.player(p1).cards_in(HAND).exactly::<2>(BATTLEGROWTH)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(growth_1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(growth_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(bolt).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(2),
            "702.26d counters on the permanent before phasing out"
        );
        assert_eq!(game.damage(bears), 3, "damage marked before phasing out");

        game.play([
            p1.cast(ripple).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(bears), "702.26b status");
        assert!(
            game.card(bears).is_in(BATTLEFIELD).of(p2),
            "702.26d no zone change"
        );
        assert!(
            !game.moved(bears).to(BATTLEFIELD).of(p2),
            "702.26d no enters"
        );
        assert!(!game.moved(bears).to(GRAVEYARD).of(p2), "702.26d no leaves");
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(2),
            "702.26d counters remain while phased out"
        );
        assert_eq!(
            game.damage(bears),
            3,
            "702.26d damage remains while phased out"
        );
        assert!(game.moved(ripple).to(GRAVEYARD).of(p1));
        game.tick();
        assert!(
            !game.has::<cards::OnBattlefield>(bears),
            "702.26b treated as though it does not exist"
        );
        assert!(
            !game.has::<cards::Creature>(bears),
            "702.26b no creature marker"
        );
        assert_eq!(game.pt(bears), None, "702.26b no effective P/T");
        assert!(
            !game.has::<cards::EffectiveColors>(bears),
            "702.26b: colours of a phased-out permanent are not visible"
        );
        assert!(
            !game.has::<cards::EffectiveSubtypes>(bears),
            "702.26b: subtypes of a phased-out permanent are not visible"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let err = game.play([p1.cast(murder)]).unwrap_err();
        let [murder_back] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        assert_eq!(
            err.rejection(),
            Some(&crate::actions::Rejected::NoLegalTargets {
                spell: murder_back.into()
            }),
            "702.26b: the phased-out creature is not a legal target"
        );
        Ok(())
    }

    #[test]
    fn a_phased_out_creature_is_not_destroyed_by_destroy_all_creatures() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE, SUBLIME_EXHALATION]).mana_pool(mana![7, W, U]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [exhalation] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
        let [phased, destroyed] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(ripple).targeting(phased).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.cast(exhalation).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.moved(destroyed).to(GRAVEYARD).of(p2),
            "702.26b example: destroy all"
        );
        assert!(
            game.has::<cards::PhasedOut>(phased),
            "702.26b example: not destroyed"
        );
        assert!(
            game.card(phased).is_in(BATTLEFIELD).of(p2),
            "702.26b example: still on the battlefield"
        );
        Ok(())
    }

    #[test]
    fn an_aura_phases_out_indirectly_with_its_creature_and_phase_in_together() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([HOLY_STRENGTH, REALITY_RIPPLE, TIME_AND_TIDE]).mana_pool(mana![W, U, U, U, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [tide] = game.player(p1).cards_in(HAND).exactly::<1>(TIME_AND_TIDE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(strength).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [aura] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HOLY_STRENGTH)?;
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(3, 4)),
            "Holy Strength bonus"
        );
        let attaches = game.did_rows::<events::Attach>().len();
        let detaches = game.did_rows::<events::Detach>().len();
        game.play([
            p1.cast(ripple).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(
            game.has::<cards::PhasedOut>(bears),
            "702.26b host phases out"
        );
        assert!(
            game.has::<cards::PhasedOut>(aura),
            "702.26g: the Aura phases out at the same time"
        );
        assert!(
            game.has::<cards::PhasedOutIndirectly>(aura),
            "702.26g: indirectly"
        );
        assert!(
            game.card(aura).is_in(BATTLEFIELD).of(p1),
            "702.26g: not buried by 704.5m"
        );
        assert_eq!(
            game.get::<cards::Enchanting>(aura),
            Some(cards::Enchanting(*bears)),
            "702.26g: still attached while phased out"
        );
        assert_eq!(
            game.did_rows::<events::Attach>().len(),
            attaches,
            "702.26j: phasing out is not becoming attached"
        );
        assert_eq!(
            game.did_rows::<events::Detach>().len(),
            detaches,
            "702.26j: phasing out is not becoming unattached"
        );
        game.play([p1.cast(tide).pass_priority(), p2.pass_priority()])?;
        assert!(
            !game.has::<cards::PhasedOut>(bears),
            "702.26c host phases in"
        );
        assert!(
            !game.has::<cards::PhasedOut>(aura),
            "702.26g: phases in along with the permanent it's attached to"
        );
        assert!(
            !game.has::<cards::PhasedOutIndirectly>(aura),
            "702.26g: indirect marker cleared"
        );
        assert_eq!(
            game.get::<cards::Enchanting>(aura),
            Some(cards::Enchanting(*bears)),
            "702.26g: still attached when both are back"
        );
        game.tick();
        game.tick();
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(3, 4)),
            "702.26g: bonus works again"
        );
        assert_eq!(
            game.did_rows::<events::Attach>().len(),
            attaches,
            "702.26j: phasing in is not becoming attached"
        );
        assert_eq!(
            game.did_rows::<events::Detach>().len(),
            detaches,
            "702.26j: phasing in is not becoming unattached"
        );
        Ok(())
    }

    #[test]
    fn an_aura_phased_out_directly_before_its_creature_phases_out_stays_directly_phased_out()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([HOLY_STRENGTH, TEFERIS_PROTECTION, REALITY_RIPPLE])
                .mana_pool(mana![6, W, W, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [protection] = game.player(p1).cards_in(HAND).exactly::<1>(TEFERIS_PROTECTION)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(strength).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [aura] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HOLY_STRENGTH)?;
        game.play([p1.cast(protection).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.has::<cards::PhasedOut>(aura),
            "702.26i: phased out directly by the spell"
        );
        assert!(
            !game.has::<cards::PhasedOutIndirectly>(aura),
            "directly, not indirectly"
        );
        assert!(
            !game.has::<cards::PhasedOut>(bears),
            "the opponent's creature is not phased out by it"
        );
        game.play([
            p1.cast(ripple).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.has::<cards::PhasedOut>(bears),
            "702.26b: host phases out afterwards"
        );
        assert!(
            !game.has::<cards::PhasedOutIndirectly>(aura),
            "702.26h: only a simultaneous phase-out is indirect; this Aura was already out"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert!(
            !game.has::<cards::PhasedOut>(bears),
            "502.1: the host phases in at its controller's untap step"
        );
        assert!(
            game.has::<cards::PhasedOut>(aura),
            "a directly phased-out Aura does not phase in with its host"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        assert!(
            !game.has::<cards::PhasedOut>(aura),
            "502.1: phases in by itself at its controller's untap step"
        );
        assert_eq!(
            game.get::<cards::Enchanting>(aura),
            Some(cards::Enchanting(*bears)),
            "702.26i: still attached, the host is in the same zone"
        );
        game.tick();
        game.tick();
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(3, 4)),
            "702.26i: bonus works again"
        );
        Ok(())
    }

    #[test]
    fn an_equipment_phasing_out_directly_and_indirectly_at_once_phases_out_indirectly() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TEFERIS_PROTECTION])
                .mana_pool(mana![3, W])
                .battlefield([BONESPLITTER, GRIZZLY_BEARS]),
            P2,
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [protection] = game.player(p1).cards_in(HAND).exactly::<1>(TEFERIS_PROTECTION)?;
        game.play([
            p1.activate_ability(bonesplitter.activated_ability()).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.pt(bears), Some(crate::pt!(4, 2)), "Bonesplitter bonus");
        game.play([p1.cast(protection).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.has::<cards::PhasedOut>(bears),
            "the spell phases out every permanent its controller controls"
        );
        assert!(
            game.has::<cards::PhasedOut>(bonesplitter),
            "the Equipment phases out at the same time"
        );
        assert!(
            game.has::<cards::PhasedOutIndirectly>(bonesplitter),
            "702.26h: simultaneously direct and indirect, it just phases out indirectly"
        );
        Ok(())
    }

    #[test]
    fn a_reconfigured_equipment_is_still_not_a_creature_when_both_phase_back_in() -> TestResult {
        use vocabulary::terms;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE, TIME_AND_TIDE])
                .mana_pool(mana![R, U, U, U, U])
                .battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]),
            P2,
        ]);
        let [rabbit] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [tide] = game.player(p1).cards_in(HAND).exactly::<1>(TIME_AND_TIDE)?;
        game.play([
            p1.activate_ability(rabbit.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            !game.has::<cards::Creature>(rabbit),
            "702.151b: attached, not a creature"
        );
        game.play([
            p1.cast(ripple).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.has::<cards::PhasedOutIndirectly>(rabbit),
            "702.26g: the Equipment phases out indirectly"
        );
        game.play([p1.cast(tide).pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert!(
            !game.has::<cards::Creature>(rabbit),
            "702.151b: still not a creature when both are back"
        );
        assert_eq!(
            game.get::<cards::Enchanting>(rabbit),
            Some(cards::Enchanting(*bears))
        );
        Ok(())
    }

    #[test]
    fn a_phased_out_permanent_generates_no_static_ability() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE])
                .mana_pool(mana![1, U])
                .battlefield([FRENZY_SLIVER, LYMPH_SLIVER]),
            P2,
        ]);
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [frenzy] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FRENZY_SLIVER)?;
        let [lymph] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LYMPH_SLIVER)?;
        game.tick();
        let assert_frenzy = |game: &mut MockGame, expected: bool| {
            use bevy::ecs::system::RunSystemOnce;

            use crate::rules;
            game.app
                .world_mut()
                .run_system_once(move |answers: rules::Rules| {
                    assert_eq!(
                        answers
                            .characteristics(*lymph, false)
                            .keywords
                            .iter()
                            .any(|keyword| keyword.id == vocabulary::keywords::frenzy(1).id),
                        expected,
                        "702.26b: a phased-out source generates no static ability"
                    );
                })
                .unwrap();
        };
        assert_frenzy(&mut game, true);
        game.play([
            p1.cast(ripple).targeting(frenzy).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(frenzy), "702.26b status");
        assert_frenzy(&mut game, false);
        Ok(())
    }

    #[test]
    fn a_phased_out_permanent_gains_no_triggered_ability() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SOUL_WARDEN])
                .hand([REALITY_RIPPLE, GRIZZLY_BEARS, GRIZZLY_BEARS])
                .mana_pool(mana![3, G, G, U]),
            P2,
        ]);
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [bears_1, bears_2] = game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        let [warden] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SOUL_WARDEN)?;
        game.play([p1.cast(bears_1).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 21, "Soul Warden triggers while phased in");
        game.play([
            p1.cast(ripple).targeting(warden).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(warden), "702.26b status");
        game.play([p1.cast(bears_2).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p1),
            21,
            "702.26b: a phased-out Soul Warden cannot trigger"
        );
        Ok(())
    }
}
