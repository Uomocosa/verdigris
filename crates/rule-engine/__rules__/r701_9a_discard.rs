use bevy::prelude::{MessageReader, MessageWriter};

use crate::Did;
use crate::Resolve;
use crate::events;
use crate::zones;
use vocabulary::logic::event::Event;

/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
pub fn r701_9a_discard(
    mut discards: MessageReader<Resolve<events::Discard>>,
    mut graveyards: zones::MoveAnnouncer,
    mut did_discard: MessageWriter<Did<events::Discard>>,
) {
    for discard in discards.read() {
        for card in &discard.cards {
            graveyards.to_graveyard(*card, events::Discard::ID);
        }
        did_discard.write(Did((**discard).clone()));
    }
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::{EXILE, GRAVEYARD, HAND};
    use vocabulary::terms;

    #[test]
    fn mind_rot_discards_every_card_when_the_hand_holds_fewer_than_two() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
            P2.hand([GRIZZLY_BEARS]),
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(mind_rot).targeting(p2).end_turn(), p2.end_turn()])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(!game.card(bears).is_in(HAND).of(p2));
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

        game.play([p1.cast_in_form(
            radical_idea,
            terms::CastForm::Alternative(terms::KeywordId("702.133a/jump-start")),
        )])?;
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
}
