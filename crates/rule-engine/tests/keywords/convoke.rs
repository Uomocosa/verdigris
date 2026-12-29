use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn casting_ledev_guardian_by_tapping_a_white_creature_for_the_white_mana() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([WHITE_KNIGHT, GRIZZLY_BEARS]).hand([LEDEV_GUARDIAN]).mana_pool(mana![3]),
        P2,
    ]);
    let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
    let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(guardian)])?;
    game.play([p1.tap([knight])])?;
    game.act(p1, actions::Action::Choose(vec![knight.into()]))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(knight.into())
        }),
        "702.51a: the Knight tapped for {{W}} is no longer untapped for generic mana"
    );
    game.play([p1.tap([])])?;
    assert!(game.stack().has(LEDEV_GUARDIAN));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    assert!(game.is_tapped(knight));
    assert!(!game.is_tapped(bears));
    Ok(())
}

#[test]
fn casting_ledev_guardian_by_tapping_a_multicoloured_creature_for_its_white_mana() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([WATCHWOLF]).hand([LEDEV_GUARDIAN]).mana_pool(mana![3]),
        P2,
    ]);
    let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    game.play([p1.cast(guardian)])?;
    game.play([p1.tap([wolf])])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(LEDEV_GUARDIAN));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    assert!(game.is_tapped(wolf));
    Ok(())
}

#[test]
fn casting_ledev_guardian_tapping_a_creature_for_generic_without_white_mana_untaps_on_undo()
-> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([LEDEV_GUARDIAN]).mana_pool(mana![3]),
        P2,
    ]);
    let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(guardian)])?;
    let err = game.play([p1.tap([bears])]).unwrap_err();
    let [guardian_back] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: guardian_back.into()
        })
    );
    assert!(!game.is_tapped(bears), "732.1: the cast is undone");
    assert_eq!(game.mana_pool(p1), mana![3]);
    Ok(())
}

#[test]
fn a_creature_tapped_for_convoke_gives_no_mana_for_the_same_spell() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([LLANOWAR_ELVES, FOREST]).hand([LEDEV_GUARDIAN]).mana_pool(mana![2]),
        P2,
    ]);
    let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
    let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    game.play([p1.cast(guardian)])?;
    game.play([p1.tap([elf])])?;
    assert!(game.is_tapped(elf));
    assert_eq!(game.mana_pool(p1), mana![2]);
    game.act(
        p1,
        actions::Action::ActivateManaAbility {
            source: elf.into(),
            produces: cards::ManaType::from(cards::Color::Green),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateManaAbility {
            permanent: elf.into()
        })
    );
    assert!(game.is_tapped(elf));
    assert_eq!(game.mana_pool(p1), mana![2]);
    let err = game.play([p1.pass_priority()]).unwrap_err();
    let [guardian_back] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: guardian_back.into()
        })
    );
    assert!(!game.is_tapped(elf), "732.1: passing abandons the cast");
    assert_eq!(game.mana_pool(p1), mana![2]);
    Ok(())
}

#[test]
fn an_awakened_land_can_convoke_for_generic_mana() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST])
            .hand([COASTAL_DISCOVERY, LEDEV_GUARDIAN])
            .mana_pool(mana![7, W, U]),
        P2,
    ]);
    let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
    let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    game.play([p1.cast(discovery).accept()])?;
    game.tick();
    game.tick();
    game.play([
        TestPlayerActions::of(p1).targeting(forest).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert!(game.has::<cards::Creature>(forest));
    assert_eq!(game.priority_player(), Some(p1.id));
    game.play([p1.cast(guardian)])?;
    game.play([p1.tap([forest])])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(LEDEV_GUARDIAN));
    assert!(game.is_tapped(forest), "the awakened land convoked");
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}

#[test]
fn artifact_spell_given_convoke_by_chief_engineer_is_paid_by_tapping_a_creature() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([CHIEF_ENGINEER, LLANOWAR_ELVES])
            .hand([CLEARWATER_GOBLET])
            .mana_pool(mana![4]),
        P2,
    ]);
    let [goblet] = game.player(p1).cards_in(HAND).exactly::<1>(CLEARWATER_GOBLET)?;
    let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    game.play([p1.cast(goblet)])?;
    game.play([p1.tap([elf])])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(CLEARWATER_GOBLET));
    assert!(
        game.is_tapped(elf),
        "702.51c: the elf convoked the artifact spell"
    );
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}

#[test]
fn hybrid_symbol_is_paid_by_convoking_a_creature_of_either_color() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([LEDEV_GUARDIAN]).hand([MERROW_SKYSWIMMER]).mana_pool(mana![3, U]),
        P2,
    ]);
    let [merrow] = game.player(p1).cards_in(HAND).exactly::<1>(MERROW_SKYSWIMMER)?;
    let [guardian] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LEDEV_GUARDIAN)?;
    game.play([p1.cast(merrow)])?;
    game.play([p1.tap([guardian])])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(MERROW_SKYSWIMMER));
    assert!(
        game.is_tapped(guardian),
        "702.51a: a white creature pays one {{W/U}}"
    );
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}

#[test]
#[ignore = "known bug: casting a spell with hybrid symbols chooses the hybrid colour itself instead of asking the caster; expected: 601.2b, the caster announces the nonhybrid equivalent cost they intend to pay for each hybrid symbol (107.4e); fix: ask the hybrid announcement at cast time (as the Phyrexian announcement in r119_4 does for life), per symbol, when both colours can pay"]
fn casting_merrow_skyswimmer_asks_which_colour_pays_each_hybrid_symbol() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([MERROW_SKYSWIMMER]).mana_pool(mana![3, W, U]), P2]);
    let [merrow] = game.player(p1).cards_in(HAND).exactly::<1>(MERROW_SKYSWIMMER)?;
    game.play([p1.cast(merrow)])?;
    let mut announced = false;
    for answer in [0, 1] {
        for _ in 0..10 {
            if matches!(game.pending_choice(), Some(actions::Choice::Modes(_))) {
                break;
            }
            game.tick();
        }
        if matches!(game.pending_choice(), Some(actions::Choice::Modes(_))) {
            announced = true;
            game.play([TestPlayerActions::of(p1).choose_modes(&[answer])])?;
        }
    }
    for _ in 0..10 {
        game.tick();
    }
    assert!(
        announced,
        "601.2b: the caster announces which colour pays each {{W/U}} instead of the engine picking"
    );
    assert!(game.stack().has(MERROW_SKYSWIMMER));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}
