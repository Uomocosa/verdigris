use crate::rules;
use frogmyr::Atom;
use vocabulary::logic::event::Event;

use crate::datalog;

pub fn translatable_restriction<E: Event>(
    event: &E,
    restriction: &rules::Restriction,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
) -> bool {
    let mut scratch = Vec::new();
    let mut scratch_next = 0;
    datalog::Solver::translate_holds(
        &restriction.condition.bind(event),
        card,
        holder,
        datalog::Solver::X_VAR,
        candidate,
        &mut scratch,
        &mut scratch_next,
    )
    .is_ok()
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::RESOLUTION_CAUSE;
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rules;
    use bevy::prelude::Entity;

    use super::translatable_restriction;
    use crate::testing;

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
        let bestowed = rules::RestrictionId::rule("test/unusable")
            .restriction(rules::has::<cards::Bestowed>().of(events::DeclareBlocker::BLOCKER));
        assert!(!translatable_restriction(
            &event, &bestowed, &card, &holder, &candidate
        ));
        let play = events::Play {
            card: Entity::PLACEHOLDER,
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        let play_card = rules::ArgRef::Arg(events::Play::CARD);
        let play_holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let play_candidate = datalog::Solver::candidate_for::<events::Play>()[0].head.clone();
        for restriction in rules::Rules::base_restrictions::<events::Play>() {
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
        let cast_candidate = datalog::Solver::candidate_for::<events::Cast>()[0].head.clone();
        for restriction in rules::Rules::base_restrictions::<events::Cast>() {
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
        let attack_candidate = datalog::Solver::candidate_for::<events::Attack>()[0].head.clone();
        for restriction in rules::Rules::base_restrictions::<events::Attack>() {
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
            datalog::Solver::candidate_for::<events::DeclareBlocker>()[0].head.clone();
        for restriction in rules::Rules::base_restrictions::<events::DeclareBlocker>() {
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
    fn deal_damage_restrictions_translate() {
        let deal = events::DealDamage {
            source: Entity::PLACEHOLDER,
            recipient: Entity::PLACEHOLDER,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        let deal_card = rules::ArgRef::Arg(events::DealDamage::SOURCE);
        let deal_holder = rules::ArgRef::Arg(events::DealDamage::RECIPIENT);
        let deal_candidate = datalog::Solver::candidate_for::<events::DealDamage>()[0].head.clone();
        let through_lookup = rules::Rules::base_restrictions::<events::DealDamage>();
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
            datalog::Solver::candidate_for::<events::Sacrifice>()[0].head.clone();
        let through_lookup = rules::Rules::base_restrictions::<events::Sacrifice>();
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
            datalog::Solver::candidate_for::<rules::Hooked<events::OpeningHandAction>>()[0]
                .head
                .clone();
        let through_lookup = rules::Rules::base_hook_restrictions::<events::OpeningHandAction>();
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
