use crate::rules;
use frogmyr::Atom;
use vocabulary::logic::event::Event;

use crate::legality;

pub fn translatable_restriction<E: Event>(
    event: &E,
    restriction: &rules::Restriction,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
) -> bool {
    let mut scratch = Vec::new();
    let mut scratch_next = 0;
    legality::DatalogLegality::translate_holds(
        &restriction.condition.bind(event),
        card,
        holder,
        legality::DatalogLegality::CARD_VAR,
        candidate,
        &mut scratch,
        &mut scratch_next,
    )
    .is_ok()
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::RESOLUTION_CAUSE;
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::players;
    use crate::rules;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::turns;
    use bevy::prelude::Entity;
    use frogmyr::Value;

    use super::translatable_restriction;
    use crate::testing;
    use vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let event = events::DeclareBlocker {
            blocker: Entity::PLACEHOLDER,
            attacker: Entity::PLACEHOLDER,
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        let card = rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER);
        let holder = rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER);
        let candidate = testing::block_candidate();
        let always = rules::RestrictionId::rule("test/usage").restriction(!rules::Condition::True);
        assert!(translatable_restriction(
            &event, &always, &card, &holder, &candidate
        ));
        let blocked = rules::RestrictionId::rule("test/unusable")
            .restriction(rules::has::<cards::Blocked>().of(events::DeclareBlocker::BLOCKER));
        assert!(!translatable_restriction(
            &event, &blocked, &card, &holder, &candidate
        ));
        let play = events::Play {
            card: Entity::PLACEHOLDER,
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        let play_card = rules::ArgRef::Arg(events::Play::CARD);
        let play_holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let play_candidate = legality::DatalogLegality::candidate_for::<events::Play>().head;
        for restriction in legality::DatalogLegality::restrictions_for::<events::Play>() {
            assert!(
                translatable_restriction(
                    &play,
                    &restriction,
                    &play_card,
                    &play_holder,
                    &play_candidate,
                ),
                "Play restriction {:?} must translate",
                restriction.id
            );
        }
    }

    #[test]
    fn cast_restrictions_translate() {
        let cast = events::Cast {
            spell: Entity::PLACEHOLDER,
            caster: players::PlayerId(Entity::PLACEHOLDER),
        };
        let cast_card = rules::ArgRef::Arg(events::Cast::SPELL);
        let cast_holder = rules::ArgRef::Arg(events::Cast::CASTER);
        let cast_candidate = legality::DatalogLegality::candidate_for::<events::Cast>().head;
        for restriction in legality::DatalogLegality::restrictions_for::<events::Cast>() {
            assert!(
                translatable_restriction(
                    &cast,
                    &restriction,
                    &cast_card,
                    &cast_holder,
                    &cast_candidate,
                ),
                "Cast restriction {:?} must translate",
                restriction.id
            );
        }
    }

    #[test]
    fn attack_restrictions_translate() {
        let attack = events::Attack {
            attacker: Entity::PLACEHOLDER,
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        let attack_card = rules::ArgRef::Arg(events::Attack::ATTACKER);
        let attack_candidate = legality::DatalogLegality::candidate_for::<events::Attack>().head;
        for restriction in legality::DatalogLegality::restrictions_for::<events::Attack>() {
            assert!(
                translatable_restriction(
                    &attack,
                    &restriction,
                    &attack_card,
                    &attack_card,
                    &attack_candidate,
                ),
                "Attack restriction {:?} must translate",
                restriction.id
            );
        }
    }

    #[test]
    fn declare_blocker_restrictions_translate() {
        let blocker = events::DeclareBlocker {
            blocker: Entity::PLACEHOLDER,
            attacker: Entity::PLACEHOLDER,
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        let blocker_card = rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER);
        let blocker_holder = rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER);
        let blocker_candidate =
            legality::DatalogLegality::candidate_for::<events::DeclareBlocker>().head;
        for restriction in legality::DatalogLegality::restrictions_for::<events::DeclareBlocker>() {
            assert!(
                translatable_restriction(
                    &blocker,
                    &restriction,
                    &blocker_card,
                    &blocker_holder,
                    &blocker_candidate,
                ),
                "DeclareBlocker restriction {:?} must translate",
                restriction.id
            );
        }
    }

    #[test]
    fn assign_combat_damage_restrictions_translate() -> TestResult {
        let assign = events::AssignCombatDamage {
            target: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            amount: 3,
        };
        let assign_card = rules::ArgRef::Arg(events::AssignCombatDamage::TARGET);
        let assign_holder = rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE);
        let assign_candidate =
            legality::DatalogLegality::candidate_for::<events::AssignCombatDamage>().head;
        let through_lookup =
            legality::DatalogLegality::restrictions_for::<events::AssignCombatDamage>();
        let expected = [events::assign_combat_damage::NOT_A_BLOCKER.restriction(
            !!rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE)
                .of(events::AssignCombatDamage::TARGET),
        )];
        assert_eq!(through_lookup.len(), expected.len());
        for (left, right) in through_lookup.iter().zip(expected.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.condition, right.condition);
            assert_eq!(left.unwaivable, right.unwaivable);
        }
        for restriction in through_lookup {
            assert!(
                translatable_restriction(
                    &assign,
                    &restriction,
                    &assign_card,
                    &assign_holder,
                    &assign_candidate,
                ),
                "AssignCombatDamage restriction {:?} must translate",
                restriction.id
            );
        }
        let (mut game, [p1, p2]) = testing::MockGame::new([
            testing::P1.battlefield([TYPHOID_RATS]),
            testing::P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [blocker, bystander] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(blocker, rats)])])?;
        game.read_rules(|answers, _legal| {
            let facts =
                legality::DatalogLegality::project_facts(answers, players::PlayerId(*p1));
            let violates = |target: Entity, source: Entity| {
                let event = events::AssignCombatDamage {
                    target,
                    source,
                    amount: 1,
                };
                let program =
                    legality::DatalogLegality::build_program(answers, &event).unwrap();
                program.evaluate(&facts).unwrap().contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::AssignCombatDamage::ID),
                        Value::Entity(target.to_bits()),
                        Value::Entity(source.to_bits()),
                        Value::Sym(events::assign_combat_damage::NOT_A_BLOCKER.card),
                    ],
                )
            };
            assert!(
                !violates(*blocker, *rats),
                "a blocked attacker assigning damage to the blocker blocking it passes ONLY_BLOCKERS"
            );
            assert!(
                violates(*bystander, *rats),
                "a blocked attacker assigning damage to a creature that is not blocking it violates ONLY_BLOCKERS"
            );
            assert!(
                answers.legal(&events::AssignCombatDamage {
                    target: *blocker,
                    source: *rats,
                    amount: 1,
                }),
                "sanity: the eval path agrees the blocker is a legal target"
            );
            assert!(
                !answers.legal(&events::AssignCombatDamage {
                    target: *p2,
                    source: *rats,
                    amount: 1,
                }),
                "a blocked attacker without trample assigning damage to the defending player violates ONLY_BLOCKERS"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn deal_damage_restrictions_translate() {
        let deal = events::DealDamage {
            source: Entity::PLACEHOLDER,
            recipient: Entity::PLACEHOLDER,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        let deal_card = rules::ArgRef::Arg(events::DealDamage::SOURCE);
        let deal_holder = rules::ArgRef::Arg(events::DealDamage::RECIPIENT);
        let deal_candidate = legality::DatalogLegality::candidate_for::<events::DealDamage>().head;
        let through_lookup = legality::DatalogLegality::restrictions_for::<events::DealDamage>();
        let expected = [events::deal_damage::ZERO_DAMAGE
            .restriction(!events::DealDamage::AMOUNT.is_amount(rules::exactly(0)))];
        assert_eq!(through_lookup.len(), expected.len());
        for (left, right) in through_lookup.iter().zip(expected.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.condition, right.condition);
            assert_eq!(left.unwaivable, right.unwaivable);
        }
        for restriction in through_lookup {
            assert!(
                translatable_restriction(
                    &deal,
                    &restriction,
                    &deal_card,
                    &deal_holder,
                    &deal_candidate,
                ),
                "DealDamage restriction {:?} must translate",
                restriction.id
            );
        }
    }

    #[test]
    fn sacrifice_restrictions_translate() {
        let sacrifice = events::Sacrifice {
            permanent: Entity::PLACEHOLDER,
            cause: rules::EventId("608.2/resolve"),
            player: players::PlayerId(Entity::PLACEHOLDER),
            source: Entity::PLACEHOLDER,
        };
        let sacrifice_card = rules::ArgRef::Arg(events::Sacrifice::PERMANENT);
        let sacrifice_candidate =
            legality::DatalogLegality::candidate_for::<events::Sacrifice>().head;
        let through_lookup = legality::DatalogLegality::restrictions_for::<events::Sacrifice>();
        let expected = [events::sacrifice::NOT_A_PERMANENT
            .restriction(!!rules::has::<cards::OnBattlefield>().of(events::Sacrifice::PERMANENT))];
        assert_eq!(through_lookup.len(), expected.len());
        for (left, right) in through_lookup.iter().zip(expected.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.condition, right.condition);
            assert_eq!(left.unwaivable, right.unwaivable);
        }
        for restriction in through_lookup {
            assert!(
                translatable_restriction(
                    &sacrifice,
                    &restriction,
                    &sacrifice_card,
                    &sacrifice_card,
                    &sacrifice_candidate,
                ),
                "Sacrifice restriction {:?} must translate",
                restriction.id
            );
        }
    }

    #[test]
    fn opening_hand_action_restrictions_translate() {
        let opening = rules::Hooked {
            hook: events::OpeningHandAction {
                card: cards::CardId(Entity::PLACEHOLDER),
            },
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        let opening_card = rules::ArgRef::Arg(rules::Hooked::<events::OpeningHandAction>::CARD);
        let opening_holder = rules::ArgRef::Arg(rules::Hooked::<events::OpeningHandAction>::PLAYER);
        let opening_candidate =
            legality::DatalogLegality::candidate_for::<rules::Hooked<events::OpeningHandAction>>()
                .head;
        let through_lookup =
            legality::DatalogLegality::hook_restrictions_for::<events::OpeningHandAction>();
        let expected = [
            events::opening_hand_action::NOT_IN_OPENING_HAND.restriction(
                !!rules::in_zone(HAND.of(rules::Hooked::<events::OpeningHandAction>::PLAYER))
                    .of(rules::Hooked::<events::OpeningHandAction>::CARD),
            ),
        ];
        assert_eq!(through_lookup.len(), expected.len());
        for (left, right) in through_lookup.iter().zip(expected.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.condition, right.condition);
            assert_eq!(left.unwaivable, right.unwaivable);
        }
        for restriction in through_lookup {
            assert!(
                translatable_restriction(
                    &opening,
                    &restriction,
                    &opening_card,
                    &opening_holder,
                    &opening_candidate,
                ),
                "OpeningHandAction restriction {:?} must translate",
                restriction.id
            );
        }
    }
}
