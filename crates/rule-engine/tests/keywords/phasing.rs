use crate::BATTLEFIELD;
use crate::CHOOSE_DEFENDING_PLAYER;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions::Choice;
use crate::cards;
use crate::events;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn a_phased_out_creature_is_not_destroyed_by_destroy_all_creatures() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([REALITY_RIPPLE, SUBLIME_EXHALATION]).mana_pool(mana![7, W, U]),
        P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
    ]);
    let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
    let [exhalation] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
    let [phased, destroyed] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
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
        P1.hand([HOLY_STRENGTH, TEFERIS_PROTECTION, REALITY_RIPPLE]).mana_pool(mana![6, W, W, U]),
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
fn an_equipment_phasing_out_directly_and_indirectly_at_once_phases_out_indirectly() -> TestResult {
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
    use magic_vocabulary::terms;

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
        p1.activate_ability(rabbit.activated_ability_at(terms::AbilityIndex(0))).targeting(bears),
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
        P1.hand([REALITY_RIPPLE]).mana_pool(mana![1, U]).battlefield([FRENZY_SLIVER, LYMPH_SLIVER]),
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
                        .any(|keyword| keyword.id == magic_vocabulary::keywords::frenzy(1).id),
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

#[test]
fn an_equipment_phased_out_directly_phases_in_attached_to_the_same_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([REALITY_RIPPLE]).mana_pool(mana![2, U]).battlefield([
            BONESPLITTER,
            GRIZZLY_BEARS,
            TAVERN_RUFFIAN,
        ]),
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
    assert_eq!(
        game.day_night(),
        turns::DayNight::Day,
        "702.145d: the daybound permanent makes it day, and 502.2 keeps day after a turn with a spell"
    );
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    assert!(
        !game.has::<cards::PhasedOut>(bonesplitter),
        "502.1: phased in at its controller's untap step"
    );
    assert_eq!(
        game.day_night(),
        turns::DayNight::Night,
        "502.2: it becomes night in this same untap step, after 502.1 phasing"
    );
    assert_eq!(
        game.pt(bears),
        Some(crate::pt!(4, 2)),
        "702.26i/502.2: the bonus counts once as it phases in, in the untap step that becomes night"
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
fn a_directly_phased_out_equipment_phases_in_unattached_if_its_creature_has_gone() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([REALITY_RIPPLE]).mana_pool(mana![2, U]).battlefield([BONESPLITTER, GRIZZLY_BEARS]),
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
fn a_phased_out_stolen_creature_phases_in_at_its_thiefs_untap_step() -> TestResult {
    fn drive_to_upkeep(
        game: &mut MockGame,
        [p1, p2, p3]: [TestPlayer; 3],
        active: TestPlayer,
    ) -> TestResult {
        let mut guard: u32 = 0;
        while !(*game.turn().active == *active.id && game.turn().step == turns::Step::Upkeep) {
            match game.pending_choice() {
                Some(Choice::Pick(choice)) if choice.id == CHOOSE_DEFENDING_PLAYER => {
                    if *choice.player == *p1.id {
                        game.play([p1.choose_defending_player(p2)])?;
                    } else if *choice.player == *p2.id {
                        game.play([p2.choose_defending_player(p1)])?;
                    } else {
                        game.play([p3.choose_defending_player(p1)])?;
                    }
                }
                _ => game.pass_priority()?,
            }
            guard = guard.saturating_add(1);
            assert!(guard < 500, "drive budget");
        }
        game.tick();
        Ok(())
    }
    use crate::events;

    let (mut game, [p1, p2, p3]) = MockGame::new([
        P1.hand([ACT_OF_TREASON, REALITY_RIPPLE]).mana_pool(mana![2, R, 1, U]),
        P2.battlefield([GRIZZLY_BEARS, BREEZEKEEPER]),
        P3,
    ]);
    let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
    let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [breezekeeper] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BREEZEKEEPER)?;
    game.play([
        p1.cast(treason).targeting(bears).pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.get::<cards::Controller>(bears),
        Some(cards::Controller(p1.id)),
        "Act of Treason: P1 controls the creature"
    );
    let gains_at_treason = game.did_rows::<events::GainControl>().len();
    game.play([
        p1.cast(ripple).targeting(bears).pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
    ])?;
    game.tick();
    assert!(game.has::<cards::PhasedOut>(bears), "702.26b status");
    assert_eq!(
        game.get::<cards::PhasedOut>(bears),
        Some(cards::PhasedOut(p1.id)),
        "502.1: the controller at the moment of phasing out is recorded"
    );
    assert_eq!(
        game.did_rows::<events::GainControl>().len(),
        gains_at_treason,
        "702.26d: phasing out announces no change of control"
    );
    drive_to_upkeep(&mut game, [p1, p2, p3], p2)?;
    assert!(
        game.has::<cards::PhasedOut>(bears) && game.has::<cards::PhasedOut>(breezekeeper),
        "502.1: bears stays out at P2's untap step; 702.26a: keeper phases out at its owner's"
    );
    drive_to_upkeep(&mut game, [p1, p2, p3], p3)?;
    assert!(
        game.has::<cards::PhasedOut>(bears),
        "502.1: P3's untap step does not phase it in either"
    );
    drive_to_upkeep(&mut game, [p1, p2, p3], p1)?;
    assert!(
        !game.has::<cards::PhasedOut>(bears) && game.has::<cards::PhasedOut>(breezekeeper),
        "502.1: bears phases in at recorded controller's untap step; keeper stays out"
    );
    game.tick();
    assert_eq!(
        game.get::<cards::Controller>(bears),
        Some(cards::Controller(p2.id)),
        "the until-end-of-turn control effect ended while it was phased out"
    );
    assert_eq!(
        game.did_rows::<events::GainControl>().len(),
        gains_at_treason,
        "702.26d: phasing in announces no change of control"
    );
    drive_to_upkeep(&mut game, [p1, p2, p3], p2)?;
    assert!(
        !game.has::<cards::PhasedOut>(breezekeeper),
        "702.26a: P2's creature phases in at its owner's next untap step"
    );
    Ok(())
}

#[test]
fn a_permanent_with_phasing_twice_phases_out_once() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield_tapped([TEST_PHASING_TWICE]), P2]);
    let [twice] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_PHASING_TWICE)?;
    let before = game
        .did_rows::<events::PhaseOut>()
        .iter()
        .filter(|row| {
            row.arg == *events::PhaseOut::PERMANENT
                && row.value == frogmyr::Value::Entity((*twice).to_bits())
        })
        .count();
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.pass_to(turns::Step::Upkeep)])?;
    assert!(
        !game.has::<cards::PhasedOut>(twice),
        "702.26a: the opponent's untap step does not phase it out"
    );
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    assert!(
        game.has::<cards::PhasedOut>(twice),
        "702.26a: phases out at its controller's untap step"
    );
    let phases_out = game
        .did_rows::<events::PhaseOut>()
        .iter()
        .filter(|row| {
            row.arg == *events::PhaseOut::PERMANENT
                && row.value == frogmyr::Value::Entity((*twice).to_bits())
        })
        .count();
    assert_eq!(
        phases_out - before,
        1,
        "702.26p: multiple instances of phasing on the same permanent are redundant"
    );
    Ok(())
}
