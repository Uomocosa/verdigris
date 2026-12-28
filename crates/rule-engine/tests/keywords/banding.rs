use crate::BATTLEFIELD;
use crate::actions;
use crate::rules;
use crate::testing::*;
use crate::turns;

#[test]
fn a_band_without_a_legal_composition_is_refused() -> TestResult {
    const BENALISH_HERO: Card = Card::from_reference(vocabulary::testing::BENALISH_HERO);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BENALISH_HERO, GRIZZLY_BEARS, GRIZZLY_BEARS]),
        P2,
    ]);
    let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BENALISH_HERO)?;
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;

    game.act(
        p1,
        actions::Action::DeclareAttackersInBands {
            attackers: vec![hero.into(), bears_1.into(), bears_2.into()],
            bands: vec![vec![hero.into(), bears_1.into(), bears_2.into()]],
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotAttack {
            attackers: vec![hero.into(), bears_1.into(), bears_2.into()],
            why: vec![actions::DeclarationWhy {
                creature: Some(bears_2.into()),
                why: rules::Why::NotMatching,
            }],
        }),
        "702.22c: a band holds at most one creature without banding"
    );
    assert!(!game.is_attacking(hero));
    assert!(!game.is_attacking(bears_1));
    assert!(!game.is_attacking(bears_2));

    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]), P2]);
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;

    game.act(
        p1,
        actions::Action::DeclareAttackersInBands {
            attackers: vec![bears_1.into(), bears_2.into()],
            bands: vec![vec![bears_1.into(), bears_2.into()]],
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotAttack {
            attackers: vec![bears_1.into(), bears_2.into()],
            why: vec![
                actions::DeclarationWhy {
                    creature: Some(bears_1.into()),
                    why: rules::Why::NotMatching,
                },
                actions::DeclarationWhy {
                    creature: Some(bears_2.into()),
                    why: rules::Why::NotMatching,
                },
            ],
        }),
        "702.22c: a band needs at least one creature with banding"
    );
    assert!(!game.is_attacking(bears_1));
    assert!(!game.is_attacking(bears_2));
    Ok(())
}

#[test]
fn the_active_player_divides_a_blockers_damage_among_a_band_it_blocks() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;

    const BENALISH_HERO: Card = Card::from_reference(vocabulary::testing::BENALISH_HERO);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BENALISH_HERO, BENALISH_HERO, GRIZZLY_BEARS]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [hero_1, hero_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BENALISH_HERO)?;
    let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers_in_bands([[hero_1, hero_2, bears_1]]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(bears_2, hero_1)])])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
    ])?;

    game.play([p1.assign_combat_damage([(hero_1.into(), 1), (hero_2.into(), 1)])])?;
    game.play([p1.pass_priority()])?;

    assert!(
        game.moved(hero_1).to(GRAVEYARD).of(p1),
        "702.22k: 1 divided to it"
    );
    assert!(
        game.moved(hero_2).to(GRAVEYARD).of(p1),
        "702.22k: 1 divided to it"
    );
    assert!(game.card(bears_1).is_in(BATTLEFIELD).of(p1));
    assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn a_banding_blocker_lets_the_defending_player_divide_the_attackers_damage() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;

    const BENALISH_HERO: Card = Card::from_reference(vocabulary::testing::BENALISH_HERO);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]),
        P2.battlefield([BENALISH_HERO, GRIZZLY_BEARS]),
    ]);
    let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [hero] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BENALISH_HERO)?;
    let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears_1]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.declare_blockers([(hero, bears_1), (bears_2, bears_1)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
    ])?;

    game.play([p2.assign_combat_damage([(hero.into(), 2)])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(
        game.moved(hero).to(GRAVEYARD).of(p2),
        "702.22j: all 2 divided to it"
    );
    assert!(game.card(bears_2).is_in(BATTLEFIELD).of(p2));
    assert_eq!(game.damage(bears_1), 3, "hero 1 + bears 2");
    assert!(game.moved(bears_1).to(GRAVEYARD).of(p1));
    Ok(())
}
