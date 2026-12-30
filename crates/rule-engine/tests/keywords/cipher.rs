use crate::actions;
use crate::cards;
use crate::mana;
use crate::pt;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, CHOOSE_TARGETS, EXILE, GRAVEYARD, HAND, MAY};

fn encode_card(
    game: &mut MockGame,
    p1: TestPlayer,
    p2: TestPlayer,
    card: TestCard,
    creature: TestCard,
    encoded_count: usize,
    targeting: Option<TestPlayer>,
) -> TestResult {
    game.tick();
    for _ in 0..40 {
        if game.priority_player() == Some(p1.id) && game.pending_choice().is_none() {
            break;
        }
        if game.pending_choice().is_some() || game.priority_player().is_none() {
            game.tick();
        } else {
            game.pass_priority()?;
        }
    }
    match targeting {
        Some(player) => {
            game.play([
                p1.cast(card).targeting(player).pass_priority(),
                p2.pass_priority(),
            ])?;
        }
        None => {
            game.play([p1.cast(card).pass_priority(), p2.pass_priority()])?;
        }
    }
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.play([p1.accept()])?;
    game.play([p1.choose([creature])])?;
    for _ in 0..40 {
        let encoded =
            game.app.world().get::<cards::LinkedObjects>(creature.into()).map_or(0, |linked| {
                linked.linked(magic_vocabulary::keywords::cipher::ENCODED).len()
            });
        if encoded == encoded_count {
            break;
        }
        game.tick();
    }
    let encoded =
        game.app.world().get::<cards::LinkedObjects>(creature.into()).map_or(0, |linked| {
            linked.linked(magic_vocabulary::keywords::cipher::ENCODED).len()
        });
    assert_eq!(
        encoded,
        encoded_count,
        "702.99a: the card is encoded on the creature (exile {} cards, graveyard {} cards, pending {:?}, stack {})",
        game.player(p1).cards_in(EXILE).count(),
        game.player(p1).cards_in(GRAVEYARD).count(),
        game.pending_choice().is_some(),
        game.stack().count()
    );
    Ok(())
}

fn attack_with(game: &mut MockGame, p1: TestPlayer, p2: TestPlayer, bears: TestCard) -> TestResult {
    for _ in 0..40 {
        if game.priority_player() == Some(p1.id) {
            break;
        }
        game.tick();
    }
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;
    Ok(())
}

fn answer_next_may(game: &mut MockGame, p1: TestPlayer, accept: bool) -> TestResult {
    for _ in 0..80 {
        if game.pending_choice().is_some() {
            if accept {
                game.play([p1.accept()])?;
            } else {
                game.play([p1.decline()])?;
            }
            return Ok(());
        }
        game.pass_priority_all()?;
    }
    Ok(())
}

fn settle_stack(game: &mut MockGame) -> TestResult {
    for _ in 0..80 {
        if game.stack().count() == 0 && game.pending_choice().is_none() {
            break;
        }
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
    }
    Ok(())
}

#[test]
fn last_thoughts_draws_then_may_be_encoded_on_a_chosen_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

    game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        1,
        "608.2c: Last Thoughts draws a card before the cipher choice, in text order"
    );
    game.play([p1.accept()])?;
    game.play([p1.choose([bears])])?;
    for _ in 0..40 {
        if game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS) {
            break;
        }
        game.tick();
    }
    assert!(
        game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS),
        "702.99a: accepting exiles the card encoded on the chosen creature"
    );
    assert!(!game.player(p1).cards_in(GRAVEYARD).has(LAST_THOUGHTS));
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LAST_THOUGHTS)?;
    for _ in 0..40 {
        let linked_to_bears =
            game.app.world().get::<cards::LinkedObjects>(exiled.into()).is_some_and(|linked| {
                linked.linked(magic_vocabulary::keywords::cipher::ENCODED) == [*bears]
            });
        if linked_to_bears {
            break;
        }
        game.tick();
    }
    let on_exiled = game.app.world().get::<cards::LinkedObjects>(exiled.into());
    assert!(
        on_exiled.is_some_and(
            |linked| linked.linked(magic_vocabulary::keywords::cipher::ENCODED) == [*bears]
        ),
        "702.99b: the exiled card is encoded on the chosen creature"
    );
    let on_bears = game.app.world().get::<cards::LinkedObjects>(bears.into());
    assert!(
        on_bears.is_some_and(
            |linked| linked.linked(magic_vocabulary::keywords::cipher::ENCODED) == [*exiled]
        ),
        "702.99b: the creature knows the card encoded on it"
    );
    assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));

    for _ in 0..40 {
        if game.priority_player() == Some(p1.id) {
            break;
        }
        game.tick();
    }
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        18,
        "510.2: the unblocked bears deals combat damage"
    );
    assert_eq!(
        game.trigger_sources(),
        vec![*bears],
        "702.99a: one encoded card gives the creature one granted triggered ability"
    );
    assert_eq!(
        game.stack().count(),
        1,
        "603.3: the granted ability is on the stack"
    );
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    answer_next_may(&mut game, p1, false)?;
    settle_stack(&mut game)?;
    assert_eq!(game.stack().count(), 0);
    assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
    Ok(())
}

#[test]
fn two_encoded_cards_give_the_creature_two_granted_triggers() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS, LAST_THOUGHTS])
            .mana_pool(mana![3, U, 3, U])
            .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [thoughts_1, thoughts_2] = game.player(p1).cards_in(HAND).exactly::<2>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    encode_card(&mut game, p1, p2, thoughts_1, bears, 1, None)?;
    encode_card(&mut game, p1, p2, thoughts_2, bears, 2, None)?;
    let on_bears = game.app.world().get::<cards::LinkedObjects>(bears.into());
    assert!(
        on_bears
            .is_some_and(
                |linked| linked.linked(magic_vocabulary::keywords::cipher::ENCODED).len() == 2
            ),
        "702.99b: several cards can be encoded on one creature"
    );

    for _ in 0..40 {
        if game.priority_player() == Some(p1.id) {
            break;
        }
        game.tick();
    }
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        18,
        "510.2: the unblocked bears deals combat damage"
    );
    let instances: Vec<_> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        2,
        "702.99a: each encoded card gives the creature its own triggered ability"
    );
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    assert_eq!(
        game.trigger_sources(),
        vec![*bears, *bears],
        "702.99a: the creature has the granted ability, from each encoded card"
    );
    assert!(
        instances.iter().all(|instance| game
            .get::<cards::Controller>(*instance)
            .is_some_and(|controller| *controller == p1.id)),
        "603.3a: the granted abilities are controlled by the creature's controller"
    );
    Ok(())
}

#[test]
fn declining_cipher_puts_last_thoughts_into_the_graveyard() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS]),
        P2,
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;
    game.tick();
    game.tick();
    assert!(
        game.moved(thoughts).to(GRAVEYARD).of(p1),
        "702.99a: declining the may leaves the card to 608.2n's graveyard"
    );
    assert!(!game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
    let on_bears = game.app.world().get::<cards::LinkedObjects>(bears.into());
    assert!(
        on_bears.is_none_or(|linked| linked
            .linked(magic_vocabulary::keywords::cipher::ENCODED)
            .is_empty()),
        "702.99b: nothing is encoded when the may is declined"
    );
    Ok(())
}

#[test]
fn last_thoughts_with_no_creature_to_encode_on_goes_to_the_graveyard_without_a_choice() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]), P2]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;

    game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
    for _ in 0..40 {
        if game.player(p1).cards_in(GRAVEYARD).has(LAST_THOUGHTS) {
            break;
        }
        game.tick();
    }
    assert!(
        game.app
            .world()
            .get_resource::<actions::PendingChoice>()
            .is_some_and(|pending| pending.is_none()),
        "702.99a: no creature you control, so no question is asked"
    );
    assert!(game.moved(thoughts).to(GRAVEYARD).of(p1));
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        1,
        "608.2c: the draw still happened"
    );
    Ok(())
}

#[test]
fn an_encoded_card_stays_exiled_when_the_creature_it_is_encoded_on_leaves_the_battlefield()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS])
            .mana_pool(mana![3, U])
            .library([FOREST; 12])
            .battlefield([LLANOWAR_ELVES, FOREST]),
        P2.hand([UNSUMMON]).battlefield([ISLAND]),
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;
    let [island] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ISLAND)?;

    game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.tick();
    game.tick();
    assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
    game.play([
        p1.pass_priority(),
        p2.activate_ability(island.mana_ability(cards::ManaType::from(cards::Color::Blue)))
            .cast(unsummon)
            .targeting(bears)
            .pass_priority(),
        p1.pass_priority(),
    ])?;
    for _ in 0..40 {
        if game.moved(bears).to(HAND).of(p1)
            && game.stack().count() == 0
            && game.priority_player() == Some(p1.id)
        {
            break;
        }
        game.tick();
    }
    assert!(game.moved(bears).to(HAND).of(p1));
    assert!(
        game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS),
        "702.99c: the card remains encoded only while the creature remains on the battlefield; leaving ends the link and the card stays exiled"
    );
    let [returned_bears] = game.player(p1).cards_in(HAND).exactly::<1>(LLANOWAR_ELVES)?;
    game.play([p1
        .activate_ability(forest.mana_ability(cards::ManaType::from(cards::Color::Green)))
        .cast(returned_bears)
        .pass_priority()])?;
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    for _ in 0..60 {
        let turn = *game.turn();
        if turn.number > 1 && turn.step == turns::Step::DeclareAttackers && turn.active == p1.id {
            break;
        }
        game.pass_priority_all()?;
    }
    let [bears_again] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    game.play([
        p1.declare_attackers([bears_again]),
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        19,
        "510.2: the returned elves deals combat damage"
    );
    assert_eq!(
        game.trigger_sources(),
        Vec::<bevy::prelude::Entity>::new(),
        "702.99c: the creature left and came back, so the encoded link is dead and no ability triggers"
    );
    assert_eq!(game.stack().count(), 0);
    Ok(())
}

#[test]
fn encoded_creature_dealing_combat_damage_may_cast_a_copy_of_the_encoded_card() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
    let hand_before = game.player(p1).cards_in(HAND).count();
    attack_with(&mut game, p1, p2, bears)?;
    assert_eq!(
        game.life(p2),
        18,
        "510.2: the unblocked bears deals combat damage"
    );
    answer_next_may(&mut game, p1, true)?;
    answer_next_may(&mut game, p1, true)?;
    settle_stack(&mut game)?;
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        hand_before + 1,
        "702.99a/707.12: the cast copy resolves and draws a card"
    );
    assert!(
        game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS),
        "702.99a: the encoded card stays encoded for the next hit"
    );
    assert!(
        game.player(p1).cards_in(GRAVEYARD).has_no(LAST_THOUGHTS),
        "707.12/704.5e: the copy is gone after resolving, not in a graveyard"
    );
    assert_eq!(
        game.player(p1).cards_in(EXILE).count(),
        1,
        "707.12: only the encoded original is in exile"
    );
    assert!(
        game.pending_choice().is_none(),
        "702.99a: the copy is not represented by a card, so its cipher ability asks nothing"
    );
    Ok(())
}

#[test]
fn declining_to_cast_the_copy_leaves_the_encoded_card_encoded() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
    let hand_before = game.player(p1).cards_in(HAND).count();
    attack_with(&mut game, p1, p2, bears)?;
    answer_next_may(&mut game, p1, true)?;
    answer_next_may(&mut game, p1, false)?;
    settle_stack(&mut game)?;
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        hand_before,
        "702.99a: declining to cast the copy draws nothing"
    );
    assert_eq!(
        game.player(p1).cards_in(EXILE).count(),
        1,
        "707.12/704.5e: the uncast copy ceases to exist; only the encoded original remains"
    );
    assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
    Ok(())
}

#[test]
fn declining_to_copy_the_encoded_card_leaves_it_encoded_and_draws_nothing() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
    let hand_before = game.player(p1).cards_in(HAND).count();
    attack_with(&mut game, p1, p2, bears)?;
    answer_next_may(&mut game, p1, false)?;
    settle_stack(&mut game)?;
    assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before);
    assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
    assert_eq!(game.player(p1).cards_in(EXILE).count(), 1);
    Ok(())
}

#[test]
fn two_different_encoded_cards_each_copy_their_own_card() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS, SHADOW_SLICE])
            .mana_pool(mana![3, U, 4, B])
            .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [slice] = game.player(p1).cards_in(HAND).exactly::<1>(SHADOW_SLICE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
    encode_card(&mut game, p1, p2, slice, bears, 2, Some(p2))?;
    let hand_before = game.player(p1).cards_in(HAND).count();
    attack_with(&mut game, p1, p2, bears)?;
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
    }
    let instances: Vec<_> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        2,
        "702.99a: each encoded card gives its own trigger"
    );
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    for _ in 0..200 {
        if game.stack().count() == 0 && game.pending_choice().is_none() {
            break;
        }
        match game.pending_choice() {
            Some(actions::Choice::Pick(pick)) if pick.id == CHOOSE_TARGETS => {
                let _ = game.play([TestPlayerActions::of(p1).targeting(p2)]);
            }
            Some(actions::Choice::Pick(pick)) if pick.id == MAY => {
                let _ = game.play([p1.accept()]);
            }
            Some(_) => game.tick(),
            None => game.pass_priority_all()?,
        }
    }
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        hand_before + 1,
        "707.12: the Last Thoughts copy drew a card"
    );
    assert_eq!(
        game.life(p2),
        12,
        "707.12: combat 2, the original Shadow Slice 3 and its copy 3"
    );
    assert_eq!(
        game.player(p1).cards_in(EXILE).count(),
        2,
        "702.99a: both encoded originals stay"
    );
    assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
    assert!(game.player(p1).cards_in(EXILE).has(SHADOW_SLICE));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(LAST_THOUGHTS));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(SHADOW_SLICE));
    Ok(())
}

#[test]
fn casting_the_copy_is_seen_by_a_whenever_you_cast_trigger() -> TestResult {
    const MONASTERY_SWIFTSPEAR: Card =
        Card::from_reference(magic_vocabulary::testing::MONASTERY_SWIFTSPEAR);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS, MONASTERY_SWIFTSPEAR])
            .mana_pool(mana![3, U, R])
            .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2,
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [swiftspear_card] = game.player(p1).cards_in(HAND).exactly::<1>(MONASTERY_SWIFTSPEAR)?;

    encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
    for _ in 0..40 {
        if game.priority_player() == Some(p1.id)
            && game.pending_choice().is_none()
            && game.stack().count() == 0
        {
            break;
        }
        game.tick();
    }
    game.play([p1.cast(swiftspear_card).pass_priority(), p2.pass_priority()])?;
    for _ in 0..40 {
        if game.stack().count() == 0 && game.priority_player() == Some(p1.id) {
            break;
        }
        game.tick();
    }
    let [swiftspear] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR)?;
    attack_with(&mut game, p1, p2, bears)?;
    for _ in 0..80 {
        if game.trigger_sources().contains(&*swiftspear) || game.pt(swiftspear) == Some(pt!(2, 3)) {
            break;
        }
        match game.pending_choice() {
            Some(actions::Choice::Pick(pick)) if pick.id == MAY => {
                let _ = game.play([p1.accept()]);
            }
            Some(_) => game.tick(),
            None => game.pass_priority_all()?,
        }
    }
    settle_stack(&mut game)?;
    assert_eq!(
        game.pt(swiftspear),
        Some(pt!(2, 3)),
        "601.2i/707.12: casting the copy is a cast, so prowess triggers for it too"
    );
    Ok(())
}

#[test]
fn an_encoded_card_that_left_exile_before_the_trigger_resolves_is_not_copied() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        P2.hand([PULL_FROM_ETERNITY]).battlefield([TUNDRA]),
    ]);
    let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [pull] = game.player(p2).cards_in(HAND).exactly::<1>(PULL_FROM_ETERNITY)?;
    let [tundra] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
    encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LAST_THOUGHTS)?;
    let hand_before = game.player(p1).cards_in(HAND).count();
    attack_with(&mut game, p1, p2, bears)?;
    assert_eq!(game.trigger_sources(), vec![*bears]);
    for _ in 0..40 {
        if game.priority_player() == Some(p2.id) && game.pending_choice().is_none() {
            break;
        }
        if game.pending_choice().is_some() {
            game.tick();
        } else {
            game.pass_priority()?;
        }
    }
    assert_eq!(game.priority_player(), Some(p2.id));
    game.play([
        p2.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::White)))
            .cast(pull)
            .targeting(exiled)
            .pass_priority(),
        p1.pass_priority(),
    ])?;
    settle_stack(&mut game)?;
    assert!(
        game.moved(exiled).to(GRAVEYARD).of(p1),
        "Pull from Eternity moves the encoded card out of exile"
    );
    assert_eq!(
        game.player(p1).cards_in(HAND).count(),
        hand_before,
        "608.2h: the card is no longer in exile, so there is nothing to copy"
    );
    assert!(
        game.pending_choice().is_none(),
        "608.2h: no copy may is offered for a card that left exile"
    );
    Ok(())
}
