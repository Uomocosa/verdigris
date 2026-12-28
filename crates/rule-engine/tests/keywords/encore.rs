use crate::actions;
use crate::cards;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD};
use vocabulary::{ASSASSIN, ELF};

#[test]
fn encore_exiles_the_adept_and_creates_a_hasty_copy_per_opponent_that_must_attack_and_is_sacrificed_at_the_next_end_step()
-> TestResult {
    use crate::events;

    let (mut game, [p1, p2, p3]) = MockGame::new([
        P1.graveyard([BRIARBLADE_ADEPT]).mana_pool(mana![3, B]),
        P2,
        P3,
    ]);
    let [adept] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BRIARBLADE_ADEPT)?;

    game.play([p1.activate_ability(adept.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;

    assert!(game.moved(adept).to(EXILE).of(p1));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(BRIARBLADE_ADEPT));
    let [token_a, token_b] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BRIARBLADE_ADEPT)?;
    for token in [token_a, token_b] {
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
                toughness: 4,
            })
        );
    }
    game.pass_priority()?;
    game.read_rules(|answers, _legal| {
        for token in [token_a, token_b] {
            assert!(
                answers
                    .rules
                    .characteristics(token.into(), true)
                    .keywords
                    .contains(&vocabulary::keywords::haste()),
                "encore copies gain haste"
            );
            assert!(
                answers.rules.required::<events::Attack>(token.into()),
                "encore copies must attack this turn"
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
    for token in [token_a, token_b] {
        assert!(
            why.contains(&actions::DeclarationWhy {
                creature: Some(token.into()),
                why: rules::Why::Required,
            }),
            "leaving a token out disobeys its attack requirement"
        );
        assert!(!game.is_attacking(token));
    }
    game.play([
        p1.pass_to(turns::Step::End),
        p2.pass_to(turns::Step::End),
        p3.pass_to(turns::Step::End),
    ])?;
    game.pass_priority()?;
    game.pass_priority_all()?;
    assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(BRIARBLADE_ADEPT));
    Ok(())
}
