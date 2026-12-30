use crate::ORDER_TRIGGERS;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::stack;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND};
use bevy::prelude::Entity;
use magic_vocabulary::terms;

#[test]
fn two_madness_cards_discarded_at_once_each_trigger_in_the_owners_order() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2.hand([FIERY_TEMPER, FIERY_TEMPER, GRIZZLY_BEARS]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [temper_1, temper_2] = game.player(p2).cards_in(HAND).exactly::<2>(FIERY_TEMPER)?;

    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([temper_1, temper_2])])?;

    assert!(
        game.moved(temper_1).to(EXILE).of(p2),
        "702.35a: both exiled this way"
    );
    assert!(
        game.moved(temper_2).to(EXILE).of(p2),
        "702.35a: both exiled this way"
    );

    let pending = game.pending_choice();
    let Some(actions::Choice::Pick(choice)) = pending else {
        panic!("expected P2 to be asked to order their madness triggers (603.3b)");
    };
    assert_eq!(choice.id, ORDER_TRIGGERS);
    assert_eq!(
        choice.player, p2.id,
        "603.3b: the owner orders their triggers"
    );
    let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(instances.len(), 2);
    let mut sources: Vec<Entity> = instances
        .iter()
        .map(|instance| game.get::<stack::PendingTrigger>(*instance).unwrap().source)
        .collect();
    sources.sort();
    let exiled = game.player(p2).cards_in(EXILE).exactly::<2>(FIERY_TEMPER)?;
    let mut expected = [*exiled[0], *exiled[1]];
    expected.sort();
    assert_eq!(sources, expected, "702.35a: one trigger per exiled card");
    game.play([p2.order_triggers([instances[0], instances[1]])])?;
    assert_eq!(
        game.stack().count(),
        2,
        "702.35a: both triggers wait on the stack"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p2.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p2.decline()])?;

    assert!(
        game.moved(temper_1).to(GRAVEYARD).of(p2),
        "702.35a: not cast, into the graveyard"
    );
    assert!(
        game.moved(temper_2).to(GRAVEYARD).of(p2),
        "702.35a: not cast, into the graveyard"
    );
    Ok(())
}

#[test]
fn in_a_three_player_game_the_madness_trigger_is_under_the_owners_control() -> TestResult {
    let (mut game, [p1, p2, p3]) = MockGame::new([
        P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2,
        P3.hand([FIERY_TEMPER, GRIZZLY_BEARS, MURDER]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [temper] = game.player(p3).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [bears] = game.player(p3).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(mind_rot).targeting(p3),
        p1.pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
    ])?;
    game.play([p3.discard([temper, bears])])?;
    game.tick();
    game.tick();

    assert!(
        game.moved(temper).to(EXILE).of(p3),
        "702.35a: exiled instead of the graveyard"
    );
    let [trigger] = game.stack().exactly_trigger::<1>(FIERY_TEMPER.trigger())?;
    assert_eq!(
        game.get::<cards::Controller>(trigger).map(|c| *c),
        Some(p3.id),
        "603.3a: the trigger is under its owner's control with three players"
    );

    game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
    game.play([p3.decline()])?;

    assert!(
        game.moved(temper).to(GRAVEYARD).of(p3),
        "702.35a: not cast, the owner puts it into their graveyard"
    );
    Ok(())
}

#[test]
fn a_discarded_madness_card_may_be_cast_for_its_madness_cost_paid_from_lands() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2.hand([FIERY_TEMPER, GRIZZLY_BEARS, MURDER]).battlefield([MOUNTAIN]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [temper] = game.player(p2).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [mountain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;

    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([temper, bears])])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(
        game.pending_choice().is_some(),
        "702.35a: the owner may cast the exiled card for its madness cost"
    );
    game.play([p2.accept()])?;
    game.act(p2, actions::Action::Choose(vec![p1.into()]))?;
    game.play([p2.activate_ability(mountain.ability())])?;

    assert!(
        game.stack().has(FIERY_TEMPER),
        "702.35a: cast for the madness cost {{R}} tapped from lands after accepting (601.2g)"
    );
    assert!(game.is_tapped(mountain));
    assert_eq!(game.mana_pool(p2), mana![]);

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p1),
        17,
        "702.35a: the madness-cast Temper deals 3"
    );
    assert!(game.moved(temper).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn a_discarded_madness_card_the_owner_cannot_pay_for_goes_to_the_graveyard() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2.hand([FIERY_TEMPER, GRIZZLY_BEARS, MURDER]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [temper] = game.player(p2).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([temper, bears])])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p2.accept()])?;
    game.act(p2, actions::Action::Choose(vec![p1.into()]))?;

    assert_eq!(game.life(p1), 20, "702.35a: the cast was not completed");
    assert!(
        game.last_rejection().is_some(),
        "732.1: the unpayable madness cast is returned"
    );
    for _ in 0..5 {
        game.tick();
    }
    assert!(
        game.moved(temper).to(GRAVEYARD).of(p2),
        "702.35a: if that player doesn't cast it, they put it into their graveyard"
    );
    Ok(())
}

#[test]
fn a_discarded_madness_creature_cast_for_its_madness_cost_stays_on_the_battlefield() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2.hand([ARROGANT_WURM, GRIZZLY_BEARS, MURDER]).mana_pool(mana![2, G]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [wurm] = game.player(p2).cards_in(HAND).exactly::<1>(ARROGANT_WURM)?;
    let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([wurm, bears])])?;
    game.tick();
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p2.accept()])?;
    game.tick();
    game.tick();

    assert!(
        game.stack().has(ARROGANT_WURM),
        "702.35a: a permanent card can be cast this way on these steps"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.player(p2).cards_in(BATTLEFIELD).has(ARROGANT_WURM),
        "702.35a: cast, the creature stays on the battlefield (it is not put into the graveyard)"
    );
    assert!(!game.moved(wurm).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn a_madness_card_discarded_in_cleanup_may_be_cast_in_cleanup() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([
            GRIZZLY_BEARS,
            LIGHTNING_BOLT,
            MURDER,
            DIVINATION,
            CANCEL,
            DISPEL,
            MIND_ROT,
            FIERY_TEMPER,
        ])
        .battlefield([MOUNTAIN]),
        P2,
    ]);
    let [temper] = game.player(p1).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    game.play([p1.end_turn(), p2.end_turn()])?;
    assert_eq!(game.turn().step, crate::turns::Step::Cleanup);

    game.play([p1.discard([temper])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "702.35a: the madness may is asked in cleanup (608.2g)"
    );
    game.play([p1.accept()])?;
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
    game.play([p1.activate_ability(mountain.ability())])?;

    assert!(game.stack().has(FIERY_TEMPER), "702.35a: cast in cleanup");

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p2), 17);
    assert!(
        game.moved(temper).to(GRAVEYARD).of(p1),
        "608.2n: the cast instant resolves into its owner's graveyard"
    );
    assert_eq!(game.turn().step, crate::turns::Step::Cleanup);
    assert_eq!(game.turn().number, 1);
    Ok(())
}

#[test]
fn pull_from_eternity_in_response_to_the_madness_trigger_puts_the_card_into_the_graveyard()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MIND_ROT, PULL_FROM_ETERNITY]).mana_pool(mana![2, B, W]),
        P2.hand([FIERY_TEMPER, GRIZZLY_BEARS, MURDER]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [pull] = game.player(p1).cards_in(HAND).exactly::<1>(PULL_FROM_ETERNITY)?;
    let [temper] = game.player(p2).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([temper, bears])])?;
    game.tick();
    game.tick();
    assert!(
        game.moved(temper).to(EXILE).of(p2),
        "702.35a: exiled this way"
    );
    let [exiled] = game.player(p2).cards_in(EXILE).exactly::<1>(FIERY_TEMPER)?;

    game.play([
        p1.cast(pull).targeting(exiled).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.moved(temper).to(GRAVEYARD).of(p2),
        "Pull from Eternity: exile to graveyard"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_none(),
        "702.35a/400.7: a card that left exile is not cast"
    );
    assert_eq!(
        game.stack().count(),
        0,
        "702.35a: nothing else on the stack"
    );
    assert!(
        game.moved(temper).to(GRAVEYARD).of(p2),
        "702.35a: still in the graveyard, moved only once by Pull"
    );
    assert_eq!(game.life(p1), 20, "702.35a: nothing was cast");
    Ok(())
}

#[test]
fn a_madness_creature_exiled_by_journey_to_nowhere_on_the_battlefield_does_not_trigger_madness()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([JOURNEY_TO_NOWHERE]).mana_pool(mana![1, W]),
        P2.battlefield([ARROGANT_WURM]),
    ]);
    let [journey] = game.player(p1).cards_in(HAND).exactly::<1>(JOURNEY_TO_NOWHERE)?;
    let [wurm] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ARROGANT_WURM)?;
    game.play([p1.cast(journey).pass_priority(), p2.pass_priority()])?;
    game.play([
        TestPlayerActions::of(p1).targeting(wurm).pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(
        game.moved(wurm).to(EXILE).of(p2),
        "Journey to Nowhere exiles the wurm"
    );
    assert_eq!(
        game.stack().count(),
        0,
        "702.35a: exiled from the battlefield, not discarded: no madness trigger"
    );
    assert!(
        game.pending_choice().is_none(),
        "702.35a: no madness cast is offered"
    );
    Ok(())
}

#[test]
fn two_madness_creatures_one_cast_one_declined() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2.hand([ARROGANT_WURM, ARROGANT_WURM, GRIZZLY_BEARS]).mana_pool(mana![2, G, 2, G]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [wurm_1, wurm_2] = game.player(p2).cards_in(HAND).exactly::<2>(ARROGANT_WURM)?;
    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([wurm_1, wurm_2])])?;
    let pending = game.pending_choice();
    let Some(actions::Choice::Pick(choice)) = pending else {
        panic!("expected P2 to be asked to order their madness triggers (603.3b)");
    };
    assert_eq!(choice.id, ORDER_TRIGGERS);
    let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
    game.play([p2.order_triggers([instances[0], instances[1]])])?;

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p2.accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.stack().count(),
        2,
        "702.35a: the cast wurm over the other trigger"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p2.decline()])?;

    let on_battlefield = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ARROGANT_WURM)?;
    assert_eq!(on_battlefield.len(), 1, "702.35a: one wurm was cast");
    let cast_wurm =
        game.moved(wurm_1).to(BATTLEFIELD).of(p2) || game.moved(wurm_2).to(BATTLEFIELD).of(p2);
    let declined_wurm =
        game.moved(wurm_1).to(GRAVEYARD).of(p2) ^ game.moved(wurm_2).to(GRAVEYARD).of(p2);
    assert!(
        cast_wurm && declined_wurm,
        "702.35a: one cast stays, the other declined to the graveyard"
    );
    assert_eq!(
        game.mana_pool(p2),
        mana![2, G],
        "702.35a: only the cast wurm's madness cost was paid"
    );
    Ok(())
}

#[test]
fn a_madness_card_discarded_as_a_cost_is_exiled_instead() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FIERY_TEMPER]).graveyard([RADICAL_IDEA]).mana_pool(mana![1, U]),
        P2,
    ]);
    let [temper] = game.player(p1).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [radical_idea] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RADICAL_IDEA)?;

    game.play([p1.cast(radical_idea).accept()])?;
    game.play([p1.discard([temper])])?;

    assert!(
        game.moved(temper).to(EXILE).of(p1),
        "702.35a: discarded as a cost, still exiled instead (701.9a)"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;

    assert!(
        game.moved(temper).to(GRAVEYARD).of(p1),
        "702.35a: the trigger resolves and puts it into the graveyard"
    );
    Ok(())
}

#[test]
fn a_madness_card_cast_normally_is_not_exiled() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([FIERY_TEMPER]).mana_pool(mana![1, R, R]), P2]);
    let [temper] = game.player(p1).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;

    game.play([
        p1.cast(temper).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.life(p2), 17);
    assert!(
        game.moved(temper).to(GRAVEYARD).of(p1),
        "702.35a: put into the graveyard without being discarded, madness does nothing"
    );
    assert_eq!(game.stack().count(), 0);
    Ok(())
}

#[test]
fn leyline_of_the_void_and_madness_on_the_same_discard_are_chosen_by_the_affected_player()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([LEYLINE_OF_THE_VOID]).hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2.hand([FIERY_TEMPER, GRIZZLY_BEARS, MURDER]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [temper] = game.player(p2).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([temper, bears])])?;
    let Some(actions::Choice::Replacement(choice)) = game.pending_choice() else {
        panic!("616.1: the affected player chooses between madness and Leyline");
    };
    assert_eq!(choice.player, p2.id, "616.1: the card's owner chooses");
    let madness_index = choice
        .options
        .iter()
        .position(|option| {
            matches!(option, rules::ReplacementOutcome::Replaced(rules::Then::Effects(effects))
            if effects.iter().any(|effect| {
                matches!(effect.kind, terms::EffectKind::Exile)
                    && effect.object
                        == Some(terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY))
            }))
        })
        .expect("616.1: madness's option exiles this card itself (THIS)");
    game.play([p2.choose_replacement(madness_index)])?;
    assert!(game.moved(temper).to(EXILE).of(p2));
    let [exiled] = game.player(p2).cards_in(EXILE).exactly::<1>(FIERY_TEMPER)?;
    assert!(
        game.get::<cards::ExileLink>(*exiled)
            .is_some_and(|link| { link.source == *exiled && link.pair == terms::LinkPair(0) }),
        "607.2b: the madness replacement's exile records its own pair (the card is the source)"
    );
    assert_eq!(
        game.stack().count(),
        1,
        "702.35a: exiled this way, the trigger triggers"
    );
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([LEYLINE_OF_THE_VOID]).hand([MIND_ROT]).mana_pool(mana![2, B]),
        P2.hand([FIERY_TEMPER, GRIZZLY_BEARS, MURDER]),
    ]);
    let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
    let [temper] = game.player(p2).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(mind_rot).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p2.discard([temper, bears])])?;
    let Some(actions::Choice::Replacement(choice)) = game.pending_choice() else {
        panic!("616.1: the affected player chooses between madness and Leyline");
    };
    let leyline_index = choice
        .options
        .iter()
        .position(|option| {
            matches!(option, rules::ReplacementOutcome::Replaced(rules::Then::Effects(effects))
                if effects.iter().all(|effect| effect.then.is_none()))
        })
        .expect("one option exiles without the madness follow-up");
    game.play([p2.choose_replacement(leyline_index)])?;
    assert!(game.moved(temper).to(EXILE).of(p2));
    assert_eq!(
        game.stack().count(),
        0,
        "702.35a: exiled by Leyline instead, not exiled this way, nothing triggers"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.moved(temper).to(EXILE).of(p2),
        "no trigger, the card stays in exile"
    );
    Ok(())
}

#[test]
fn a_madness_card_discarded_in_cleanup_is_exiled_and_its_trigger_reopens_cleanup() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([
            GRIZZLY_BEARS,
            LIGHTNING_BOLT,
            MURDER,
            DIVINATION,
            CANCEL,
            DISPEL,
            MIND_ROT,
            FIERY_TEMPER,
        ]),
        P2,
    ]);
    let [temper] = game.player(p1).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
    game.play([p1.end_turn(), p2.end_turn()])?;
    assert_eq!(game.turn().step, turns::Step::Cleanup);

    game.play([p1.discard([temper])])?;

    assert!(
        game.moved(temper).to(EXILE).of(p1),
        "702.35a: discarded at cleanup (514.1), exiled instead of put into the graveyard"
    );
    assert_eq!(
        game.stack().count(),
        1,
        "514.3a: the madness trigger is waiting to be put on the stack"
    );
    assert_eq!(
        game.priority().holder,
        Some(p1.id),
        "514.3a: the active player gets priority"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;

    assert!(
        game.moved(temper).to(GRAVEYARD).of(p1),
        "702.35a: the trigger resolves and puts it into the graveyard"
    );
    assert_eq!(
        game.turn().step,
        turns::Step::Cleanup,
        "514.3a: another cleanup step begins"
    );
    assert_eq!(game.turn().number, 1);
    Ok(())
}
