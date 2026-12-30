use crate::HAND;
use crate::actions;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;

const RIOT_WURM: Card = Card {
    name: TestCardName("Riot Wurm"),
    definition: || {
        use magic_vocabulary::prelude::*;
        card! {
            cards::creature("Riot Wurm", cost![R, G], pt!(5, 5));
            devour(1),
            riot(),
        }
    },
};

#[test]
fn riot_declined_enters_without_a_counter_and_can_attack() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;

    const RIOT_TWICE_GOBLIN: Card = Card {
        name: TestCardName("Riot Twice Goblin"),
        definition: || {
            use magic_vocabulary::prelude::*;
            card! {
                cards::creature("Riot Twice Goblin", cost![R, G], pt!(2, 2))
                    .subtype(GOBLIN);
                riot(),
                riot(),
            }
        },
    };

    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([ZHUR_TAA_GOBLIN]).mana_pool(mana![R, G]), P2]);
    let [goblin] = game.player(p1).cards_in(HAND).exactly::<1>(ZHUR_TAA_GOBLIN)?;
    game.play([p1.cast(goblin).pass_priority(), p2.pass_priority()])?;

    let Some(actions::Choice::Replacement(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose whether Zhur-Taa Goblin enters with a counter");
    };
    assert_eq!(choice.player, p1.id);
    assert_eq!(choice.options.len(), 2);
    game.play([p1.choose_replacement(1)])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZHUR_TAA_GOBLIN)?;
    assert_eq!(game.get::<counters::Counters>(entered), None);
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([entered]),
    ])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.is_attacking(entered));

    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([RIOT_TWICE_GOBLIN]).mana_pool(mana![R, G]), P2]);
    let [twice] = game.player(p1).cards_in(HAND).exactly::<1>(RIOT_TWICE_GOBLIN)?;
    game.play([p1.cast(twice).pass_priority(), p2.pass_priority()])?;
    let Some(actions::Choice::Replacement(first)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose the first riot instance");
    };
    assert_eq!(first.options.len(), 4);
    game.play([p1.choose_replacement(0)])?;
    let Some(actions::Choice::Replacement(second)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose the second riot instance");
    };
    assert_eq!(second.options.len(), 2);
    game.play([p1.choose_replacement(0)])?;
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIOT_TWICE_GOBLIN)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 2);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));

    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([RIOT_TWICE_GOBLIN]).mana_pool(mana![R, G]), P2]);
    let [twice] = game.player(p1).cards_in(HAND).exactly::<1>(RIOT_TWICE_GOBLIN)?;
    game.play([p1.cast(twice).pass_priority(), p2.pass_priority()])?;
    game.play([p1.choose_replacement(0)])?;
    game.play([p1.choose_replacement(1)])?;
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIOT_TWICE_GOBLIN)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([entered]),
    ])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.is_attacking(entered));
    Ok(())
}

#[test]
fn riot_counter_branch_enters_with_one_counter_and_no_haste() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;

    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([ZHUR_TAA_GOBLIN]).mana_pool(mana![R, G]), P2]);
    let [goblin] = game.player(p1).cards_in(HAND).exactly::<1>(ZHUR_TAA_GOBLIN)?;
    game.play([p1.cast(goblin).pass_priority(), p2.pass_priority()])?;

    let Some(actions::Choice::Replacement(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose a counter for Zhur-Taa Goblin");
    };
    assert_eq!(choice.player, p1.id);
    assert_eq!(choice.options.len(), 2);
    game.play([p1.choose_replacement(0)])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZHUR_TAA_GOBLIN)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    assert_eq!(game.pt(entered), Some(crate::pt!(3, 3)));
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;
    game.act(p1, actions::Action::DeclareAttackers(vec![entered.into()]))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotAttack {
            attackers: vec![entered.into()],
            why: vec![actions::DeclarationWhy {
                creature: Some(entered.into()),
                why: rules::Why::Restriction(events::attack::SUMMONING_SICK),
            }],
        })
    );
    assert!(!game.is_attacking(entered));
    Ok(())
}

#[test]
fn riot_wurm_devouring_nothing_and_declining_riot_can_attack() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::counters;

    use crate::HAND;
    use magic_vocabulary::terms::{EnteringChoice, EnteringModification, ReplacementOutcome};

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([RIOT_WURM]).mana_pool(mana![R, G]),
        P2,
    ]);
    let [wurm] = game.player(p1).cards_in(HAND).exactly::<1>(RIOT_WURM)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(wurm).pass_priority(), p2.pass_priority()])?;
    let Some(actions::Choice::Replacement(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose an entering replacement for Riot Wurm");
    };
    let devour = choice
        .options
        .iter()
        .position(|option| {
            matches!(
                option,
                ReplacementOutcome::Modified(EnteringModification::AsEnters {
                    choice,
                    ..
                }) if matches!(&**choice, EnteringChoice::Sacrifice(_))
            )
        })
        .expect("one option is devour");
    game.play([p1.choose_replacement(devour)])?;
    game.act(p1, actions::Action::Choose(vec![]))?;
    let Some(actions::Choice::Replacement(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose whether Riot Wurm enters with a counter");
    };
    let declined = choice
        .options
        .iter()
        .position(|option| {
            matches!(
                option,
                ReplacementOutcome::Modified(EnteringModification::Declined(Some(_)))
            )
        })
        .expect("one option declines the riot counter");
    game.play([p1.choose_replacement(declined)])?;
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIOT_WURM)?;
    assert_eq!(game.get::<counters::Counters>(entered), None);
    assert!(game.player(p1).cards_in(BATTLEFIELD).has(GRIZZLY_BEARS));
    assert!(!game.moved(bears).to(GRAVEYARD).of(p1));
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([entered]),
    ])?;
    assert_eq!(game.last_rejection(), None);
    assert!(
        game.is_attacking(entered),
        "702.136a: riot declined, so it gains haste even though devour sacrificed nothing"
    );
    let on_stack = game
        .get::<crate::zones::LeftZone>(wurm)
        .map(|left| *left)
        .expect("the hand card's successor is the spell on the stack");
    assert_eq!(
        game.get::<crate::stack::EnteringChoicesMade>(on_stack)
            .map(|made| made.count(magic_vocabulary::terms::KeywordId("702.82/devour"), 0)),
        Some(0),
        "702.82b: nothing sacrificed, so it devoured 0 creatures"
    );
    Ok(())
}

#[test]
fn riot_wurm_devouring_a_creature_and_declining_riot_can_attack() -> TestResult {
    use crate::{GRAVEYARD, PLUS_ONE_PLUS_ONE, counters};

    use crate::{BATTLEFIELD, HAND};
    use magic_vocabulary::terms::{EnteringChoice, EnteringModification, ReplacementOutcome};

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([RIOT_WURM]).mana_pool(mana![R, G]),
        P2,
    ]);
    let [wurm] = game.player(p1).cards_in(HAND).exactly::<1>(RIOT_WURM)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(wurm).pass_priority(), p2.pass_priority()])?;
    let Some(actions::Choice::Replacement(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose an entering replacement for Riot Wurm");
    };
    let devour = choice
        .options
        .iter()
        .position(|option| {
            matches!(
                option,
                ReplacementOutcome::Modified(EnteringModification::AsEnters {
                    choice,
                    ..
                }) if matches!(&**choice, EnteringChoice::Sacrifice(_))
            )
        })
        .expect("one option is devour");
    game.play([p1.choose_replacement(devour)])?;
    game.play([p1.sacrifice([bears])])?;
    let Some(actions::Choice::Replacement(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose whether Riot Wurm enters with a counter");
    };
    let declined = choice
        .options
        .iter()
        .position(|option| {
            matches!(
                option,
                ReplacementOutcome::Modified(EnteringModification::Declined(Some(_)))
            )
        })
        .expect("one option declines the riot counter");
    game.play([p1.choose_replacement(declined)])?;
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIOT_WURM)?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    let on_stack = game
        .get::<crate::zones::LeftZone>(wurm)
        .map(|left| *left)
        .expect("the hand card's successor is the spell on the stack");
    assert_eq!(
        game.get::<crate::stack::EnteringChoicesMade>(on_stack)
            .map(|made| made.count(magic_vocabulary::terms::KeywordId("702.82/devour"), 0)),
        Some(1),
        "702.82b: one creature sacrificed, recorded under the devour keyword id"
    );
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([entered]),
    ])?;
    assert_eq!(game.last_rejection(), None);
    assert!(
        game.is_attacking(entered),
        "702.136a: riot declined, so it gains haste after devouring one creature"
    );
    Ok(())
}
