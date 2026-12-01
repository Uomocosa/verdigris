use crate::cards;
use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_candidate;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_has;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_object;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_player;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_violates;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_waived;
#[cfg(test)]
use frogmyr::rules;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
const ATTACK: &str = events::Attack::ID.0;
#[cfg(test)]
const CREATURE: &str = events::attack::NOT_A_CREATURE.card;
#[cfg(test)]
const CONTROLS: &str = events::attack::NOT_CONTROLLED.card;
#[cfg(test)]
const UNTAPPED: &str = events::attack::TAPPED.card;
#[cfg(test)]
const SUMMONING_SICK: &str = events::attack::SUMMONING_SICK.card;
#[cfg(test)]
const IS_CREATURE: &str = legality::DatalogLegality::CREATURE;
#[cfg(test)]
const IS_ON_BATTLEFIELD: &str = legality::DatalogLegality::ON_BATTLEFIELD;
#[cfg(test)]
const IS_TAPPED: &str = legality::DatalogLegality::TAPPED;
#[cfg(test)]
const IS_SUMMONING_SICK: &str = legality::DatalogLegality::SUMMONING_SICK;

/// 508.1a The active player chooses which creatures that they control, if any, will attack.
/// The chosen creatures must be untapped, they can’t also be battles, and each one must either
/// have haste or have been controlled by the active player continuously since the turn began.
///
/// # See also
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its
/// activation cost can’t be activated unless the creature has been under its controller’s
/// control continuously since their most recent turn began. A creature can’t attack unless it
/// has been under its controller’s control continuously since their most recent turn began.
/// This rule is informally called the “summoning sickness” rule.
///
/// 702.10b If a creature has haste, it can attack even if it hasn’t been controlled by its
/// controller continuously since their most recent turn began. (See rule 302.6.)
///
/// 508.1c The active player checks each creature they control to see whether it’s affected by
/// any restrictions (effects that say a creature can’t attack, or that it can’t attack unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// attackers is illegal.
///
/// # Notes
///
/// The `CONTROLS` restriction reads “creatures that they control” (508.1a) as
/// `has::<OnBattlefield>()`: an attacker controlled by another player but on the battlefield
/// is not flagged. The `SUMMONING_SICK` restriction reads “each one must either have haste or
/// have been controlled … continuously since the turn began” (508.1a, 302.6, 702.10b) as an
/// unconditional `!has::<SummoningSick>()`: a creature with haste that is still summoning
/// sick is not exempted. Both gaps are shared with the vocabulary copy of these restrictions.
pub fn r508_1a_declare_attackers() -> Vec<rules::Restriction> {
    vec![
        events::attack::NOT_A_CREATURE
            .restriction(rules::has::<cards::Creature>().of(events::Attack::ATTACKER)),
        events::attack::NOT_CONTROLLED
            .restriction(rules::has::<cards::OnBattlefield>().of(events::Attack::ATTACKER)),
        events::attack::TAPPED
            .restriction((!rules::has::<cards::Tapped>()).of(events::Attack::ATTACKER)),
        events::attack::SUMMONING_SICK
            .restriction((!rules::has::<cards::SummoningSick>()).of(events::Attack::ATTACKER)),
    ]
}

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        candidate(ATTACK, C, P) <- object(C), player(P);
        violates(ATTACK, C, P, CREATURE) <- candidate(ATTACK, C, P), !has(C, IS_CREATURE), !waived(ATTACK, C, P, CREATURE);
        violates(ATTACK, C, P, CONTROLS) <- candidate(ATTACK, C, P), !has(C, IS_ON_BATTLEFIELD), !waived(ATTACK, C, P, CONTROLS);
        violates(ATTACK, C, P, UNTAPPED) <- candidate(ATTACK, C, P), has(C, IS_TAPPED), !waived(ATTACK, C, P, UNTAPPED);
        violates(ATTACK, C, P, SUMMONING_SICK) <- candidate(ATTACK, C, P), has(C, IS_SUMMONING_SICK), !waived(ATTACK, C, P, SUMMONING_SICK)
    ]
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::legality_rules;
    use crate::mana;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;

    use super::expected;

    #[test]
    fn test_usage() {
        assert_eq!(
            expected().len(),
            5,
            "candidate plus one hand-written violates rule per Attack restriction"
        );
    }

    #[test]
    fn translated_attack_rules_match_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, FOREST, TEST_BATTLE_FERVOR])
                .battlefield_tapped([GRIZZLY_BEARS])
                .hand([GRIZZLY_BEARS, WALKING_CORPSE])
                .mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        let [first, second] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let tapped = if game.has::<cards::Tapped>(*first) {
            *first
        } else {
            *second
        };
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Attack {
                attacker: tapped,
                player: viewer,
            };
            let _ = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected(),
                4,
            );
        })
        .unwrap();
        Ok(())
    }
}
