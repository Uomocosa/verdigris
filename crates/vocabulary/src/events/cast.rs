use crate::logic;
use crate::logic::event::Event;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("601.2a/priority");
pub const FROM_HAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/from-hand");
pub const OWNS: logic::RestrictionId = logic::RestrictionId::rule("601.2a/owns");
pub const NOT_A_LAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-a-land");
pub const TIMING: logic::RestrictionId = logic::RestrictionId::rule("601.2a/timing");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Cast {
    #[arg]
    pub spell: Entity,
    #[arg]
    pub caster: terms::PlayerId,
}

impl Event for Cast {
    const ID: terms::EventId = terms::EventId("601.2a/cast");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CASTER);

    #[atomic_delegate(Cast, Event)]
    fn restrictions() -> Vec<terms::Restriction> {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use crate::HAND;

    use super::Cast;
    use super::FROM_HAND;
    use super::NOT_A_LAND;
    use super::OWNS;
    use super::PRIORITY;
    use super::TIMING;

    #[test]
    fn test_usage() {
        assert_eq!(Cast::ID, terms::EventId("601.2a/cast"));
        assert_eq!(Cast::HOLDER, terms::ArgRef::Arg(Cast::CASTER));
        let restrictions = Cast::restrictions();
        assert_eq!(restrictions.len(), 5);
        assert_eq!(restrictions[0].id, PRIORITY);
        assert_eq!(
            restrictions[0].condition,
            card_text::has_priority(Cast::CASTER)
        );
        assert_eq!(restrictions[1].id, FROM_HAND);
        assert_eq!(
            restrictions[1].condition,
            card_text::in_zone(HAND, Cast::CASTER).of(Cast::SPELL)
        );
        assert_eq!(restrictions[2].id, OWNS);
        assert_eq!(
            restrictions[2].condition,
            card_text::points_to::<terms::Owner>(Cast::CASTER).of(Cast::SPELL)
        );
        assert_eq!(restrictions[3].id, NOT_A_LAND);
        assert_eq!(
            restrictions[3].condition,
            (!card_text::card_type(terms::CardType::Land)).of(Cast::SPELL)
        );
        assert!(restrictions[3].unwaivable);
        assert_eq!(restrictions[4].id, TIMING);
        assert_eq!(
            restrictions[4].condition,
            card_text::card_type(terms::CardType::Instant).of(Cast::SPELL)
                | (card_text::main_phase()
                    & card_text::stack_empty()
                    & card_text::active_player(Cast::CASTER))
        );
        assert!(
            Cast::restrictions()
                .iter()
                .filter(|restriction| restriction.id != NOT_A_LAND)
                .all(|restriction| !restriction.unwaivable)
        );
        assert_eq!(Cast::args(), &[Cast::SPELL, Cast::CASTER,]);
    }

    #[test]
    fn restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for restriction in Cast::restrictions() {
            let id = restriction.id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {:?} rule number not found in Comprehensive Rules",
                restriction.id,
            );
        }
    }
}
