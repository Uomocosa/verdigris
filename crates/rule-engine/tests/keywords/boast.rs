use crate::BATTLEFIELD;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use magic_vocabulary::terms;

const USHER_OF_THE_FALLEN: Card =
    Card::from_reference(magic_vocabulary::testing::USHER_OF_THE_FALLEN);

const HUMAN_WARRIOR_TOKEN: Card =
    Card::from_reference(magic_vocabulary::testing::tokens::HUMAN_WARRIOR_TOKEN);

#[test]
fn boast_only_after_attacking_and_once_each_turn() -> TestResult {
    fn listed_action(game: &MockGame, action: &actions::Action) -> Option<rules::Legality> {
        game.app
            .world()
            .resource::<actions::LegalActions>()
            .actions
            .iter()
            .find(|(a, _)| a == action)
            .map(|(_, l)| l.clone())
    }
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([USHER_OF_THE_FALLEN, TUNDRA, TUNDRA, TUNDRA, TUNDRA])
            .mana_pool(mana![1, W]),
        P2,
    ]);
    let [usher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(USHER_OF_THE_FALLEN)?;
    let [tundra_1, tundra_2, tundra_3, tundra_4] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(TUNDRA)?;
    let ability = actions::Action::ActivateAbility {
        source: usher.into(),
        ability: terms::AbilityIndex(0),
    };
    game.act(p1, ability.clone())?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: usher.into()
        })
    );
    let before = listed_action(&game, &ability);
    assert!(
        matches!(&before, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::ONLY_IF))),
        "the boast ability is listed as illegal before the creature attacked: {before:?}"
    );

    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([usher]),
    ])?;
    game.play([p1
        .activate_ability(tundra_1.mana_ability(cards::ManaType::from(cards::Color::White)))
        .activate_ability(tundra_2.mana_ability(cards::ManaType::from(cards::Color::White)))])?;
    assert_eq!(
        listed_action(&game, &ability),
        Some(rules::Legality::Legal),
        "the boast ability is listed as legal after the creature attacked"
    );
    game.play([p1.activate_ability(usher.activated_ability())])?;

    assert!(game.last_rejection().is_none());
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [human_warrior] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUMAN_WARRIOR_TOKEN)?;
    assert!(game.has::<cards::Token>(human_warrior));
    assert_eq!(game.pt(human_warrior), Some(crate::pt!(1, 1)));
    assert_eq!(
        game.did_rows::<events::Activate>()
            .iter()
            .filter(|row| row.arg == *events::Activate::PERMANENT)
            .count(),
        1
    );

    game.play([p1
        .activate_ability(tundra_3.mana_ability(cards::ManaType::from(cards::Color::White)))
        .activate_ability(tundra_4.mana_ability(cards::ManaType::from(cards::Color::White)))])?;
    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: usher.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: usher.into()
        })
    );
    assert!(game.read_rules(|answers, _legal| {
        let event = events::Activate { permanent: *usher, player: p1.id, permanent_symbols: 0, ability: 0 };
        datalog::Solver::legality(answers, &event, p1.id).unwrap()
    }).is_some_and(|verdict| matches!(verdict, Some(rules::Legality::Illegal(ref reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::ONCE_EACH_TURN)))),
        "the second boast is the Datalog 602.5b once-each-turn restriction");
    assert_eq!(
        game.player(p1).cards_in(BATTLEFIELD).matching(HUMAN_WARRIOR_TOKEN).len(),
        1
    );
    assert_eq!(
        game.did_rows::<events::Activate>()
            .iter()
            .filter(|row| row.arg == *events::Activate::PERMANENT)
            .count(),
        1
    );
    Ok(())
}
