use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD};
use magic_vocabulary::terms;

#[test]
fn craft_exiles_the_permanent_and_a_material_and_returns_it_transformed() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([IDOL_OF_THE_DEEP_KING, SKY_SKIFF, GRIZZLY_BEARS]).mana_pool(mana![2, R]),
        P2,
    ]);
    let [idol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IDOL_OF_THE_DEEP_KING)?;
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(idol.activated_ability())])?;
    assert!(
        game.pending_choice().is_some(),
        "702.167a: choosing the material is asked while activating"
    );
    game.act(p1, actions::Action::Choose(vec![skiff.into()]))?;
    assert_eq!(
        game.last_rejection().cloned(),
        None,
        "the material choice is legal"
    );
    game.tick();
    game.tick();
    assert!(
        game.moved(idol).to(EXILE).of(p1),
        "702.167a: exile this permanent"
    );
    assert!(
        game.moved(skiff).to(EXILE).of(p1),
        "702.167a: exile the material"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    let crafted: Vec<_> = game
        .player(p1)
        .cards_in(BATTLEFIELD)
        .objects
        .iter()
        .filter_map(|object| match object {
            ZoneObject::Card { card, .. } => Some(*card),
            ZoneObject::Trigger { .. } => None,
        })
        .filter(|card| {
            game.get::<cards::CardDefinition>(*card)
                .is_some_and(|definition| definition.up() == terms::Face::Back)
        })
        .collect();
    assert_eq!(crafted.len(), 1, "702.167a: the card returned transformed");
    let crafted = crafted[0];
    let definition = game.get::<cards::CardDefinition>(crafted).unwrap();
    assert_eq!(
        definition.up(),
        terms::Face::Back,
        "702.167a/712.14a: returned transformed, back face up"
    );
    assert_eq!(*definition.name, "Sovereign's Macuahuitl");

    game.play([TestPlayerActions::of(p1).targeting(bears)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.get::<cards::Enchanting>(crafted),
        Some(cards::Enchanting(*bears)),
        "the back face's enters trigger attaches it"
    );
    assert_eq!(
        game.pt(bears),
        Some(crate::pt!(4, 2)),
        "equipped creature gets +2/+0"
    );
    Ok(())
}

#[test]
fn craft_exiles_a_graveyard_card_as_the_material() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([IDOL_OF_THE_DEEP_KING]).graveyard([BONESPLITTER]).mana_pool(mana![2, R]),
        P2,
    ]);
    let [idol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IDOL_OF_THE_DEEP_KING)?;
    let [bonesplitter] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BONESPLITTER)?;

    game.play([p1.activate_ability(idol.activated_ability())])?;
    assert!(
        game.pending_choice().is_some(),
        "702.167b: a graveyard card is a material"
    );
    game.act(p1, actions::Action::Choose(vec![bonesplitter.into()]))?;
    assert_eq!(
        game.last_rejection().cloned(),
        None,
        "the graveyard material is legal"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();

    assert!(
        game.moved(bonesplitter).to(EXILE).of(p1),
        "the graveyard material is exiled"
    );
    let crafted: Vec<_> = game
        .player(p1)
        .cards_in(BATTLEFIELD)
        .objects
        .iter()
        .filter_map(|object| match object {
            ZoneObject::Card { card, .. } => Some(*card),
            ZoneObject::Trigger { .. } => None,
        })
        .filter(|card| {
            game.get::<cards::CardDefinition>(*card)
                .is_some_and(|definition| definition.up() == terms::Face::Back)
        })
        .collect();
    assert_eq!(crafted.len(), 1, "702.167a: returned transformed");
    Ok(())
}

#[test]
fn craft_without_materials_cannot_be_activated() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([IDOL_OF_THE_DEEP_KING]).mana_pool(mana![2, R]),
        P2,
    ]);
    let [idol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IDOL_OF_THE_DEEP_KING)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: idol.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection().cloned(),
        Some(actions::Rejected::CannotActivateAbility {
            permanent: idol.into()
        }),
        "702.167a/118.3: no other artifact to exile, so the cost cannot be paid"
    );
    assert!(game.stack().is_empty());
    assert!(game.card(idol).is_in(BATTLEFIELD).of(p1));
    assert!(game.pending_choice().is_none());
    Ok(())
}
