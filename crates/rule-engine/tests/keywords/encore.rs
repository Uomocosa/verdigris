use crate::actions;
use crate::cards;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD};
use bevy::prelude::Entity;
use magic_vocabulary::{ASSASSIN, ELF};

#[test]
fn encore_exiles_the_adept_and_creates_a_hasty_copy_per_opponent_that_must_attack_and_is_sacrificed_at_the_next_end_step()
-> TestResult {
    let (mut game, [p1, p2, p3]) = MockGame::new([
        P1.graveyard([BRIARBLADE_ADEPT]).mana_pool(mana![3, B]),
        P2.battlefield([GRIZZLY_BEARS]),
        P3,
    ]);
    let [adept] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BRIARBLADE_ADEPT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(adept.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;

    assert!(game.moved(adept).to(EXILE).of(p1));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(BRIARBLADE_ADEPT));
    let [token_a, token_b] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BRIARBLADE_ADEPT)?;
    for token in [token_a, token_b] {
        assert_encore_copy(&game, token);
    }
    game.pass_priority()?;
    game.read_rules(|answers, _legal| {
        for token in [token_a, token_b] {
            assert!(
                answers
                    .rules
                    .characteristics(token.into(), true)
                    .keywords
                    .contains(&magic_vocabulary::keywords::haste()),
                "encore copies gain haste"
            );
        }
    })
    .unwrap();

    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p3.pass_to(turns::Step::DeclareAttackers),
    ])?;
    game.play([p1.choose_defending_player(p2)])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p3.pass_to(turns::Step::DeclareAttackers),
    ])?;
    game.act(p1, actions::Action::DeclareAttackers(vec![]))?;
    let Some(actions::Rejected::CannotAttack { why, .. }) = game.last_rejection() else {
        panic!("declaring no attackers is illegal while the tokens can attack");
    };
    let required = |token: TestCard| actions::DeclarationWhy {
        creature: Some(token.into()),
        why: rules::Why::Required,
    };
    assert!(
        why.contains(&required(token_a)) && !why.contains(&required(token_b)),
        "702.141a: only the token created for the defending player must attack this combat"
    );
    game.play([p1.declare_attackers([token_a])])?;
    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    assert!(
        game.is_attacking(token_a),
        "702.141a: the token attacks that opponent"
    );
    assert_eq!(
        game.get::<cards::Attacking>(token_a).map(|attacking| *attacking),
        Some(p2.id),
        "702.141a: the token created for the defending player attacks that player"
    );
    assert!(!game.is_attacking(token_b));
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p3.pass_to(turns::Step::CombatDamage),
    ])?;
    game.play([
        p1.pass_to(turns::Step::End),
        p2.pass_to(turns::Step::End),
        p3.pass_to(turns::Step::End),
    ])?;
    game.pass_priority()?;
    game.pass_priority_all()?;
    let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
        panic!("expected P1 to order the two sacrifice triggers (603.3b)");
    };
    let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
    assert_eq!(
        instances.len(),
        2,
        "702.141a: one sacrifice trigger per token"
    );
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(BRIARBLADE_ADEPT));
    Ok(())
}

fn assert_encore_copy(game: &MockGame, token: TestCard) {
    assert!(game.has::<cards::Token>(token));
    let definition = game.get::<cards::CardDefinition>(token).unwrap();
    assert_eq!(definition.name, "Briarblade Adept".into());
    assert_eq!(
        game.get::<cards::EffectiveColors>(token).unwrap().to_vec(),
        vec![cards::Color::Black]
    );
    assert!(definition.type_line.subtypes.contains(&ELF));
    assert!(definition.type_line.subtypes.contains(&ASSASSIN));
    assert_eq!(
        game.pt(token),
        Some(cards::PowerToughness {
            power: 3,
            toughness: 4
        })
    );
}
