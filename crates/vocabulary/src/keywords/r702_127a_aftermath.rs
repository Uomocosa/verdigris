use crate::events;
use crate::prelude::*;

/// 702.127a
///
/// Aftermath is an ability found on some split cards (see rule 709, “Split Cards”). It
/// represents three static abilities. “Aftermath” means “You may cast this half of this
/// split card from your graveyard,” “This half of this split card can’t be cast from any
/// zone other than a graveyard,” and “If this spell was cast from a graveyard, exile it
/// instead of putting it anywhere else any time it would leave the stack.”
///
/// # Notes
///
/// The graveyard permission is a waiver on `events::cast::NOT_IN_HAND` while the spell is
/// in its caster's graveyard (the disturb shape, 702.146a), and the exile is a stack
/// replacement in the flashback shape (702.34a), gated on
/// `Condition::CastFromZone(Graveyard)` rather than a paid alternative cost: aftermath
/// is cast for the half's own mana cost (709.3a), not an alternative cost (118.9).
/// “This half can’t be cast from any zone other than a graveyard” is the face-aware
/// gate in `split_half_usable`: the aftermath half is usable only from its caster's
/// graveyard, even if another effect would allow casting it from elsewhere (Scryfall
/// ruling 2017-04-18: “If another effect allows you to cast a split card with aftermath
/// from any zone other than a graveyard, you can’t cast the half with aftermath.”).
///
/// Difference from the CR, recorded not chased (rule 12): that same ruling continues
/// “If another effect allows you to cast a split card with aftermath from a graveyard,
/// you may cast either half,” but here the half without aftermath is never usable from
/// a graveyard, because its only graveyard waiver in the pool is aftermath's own and
/// the gate cannot tell the two waivers apart. No card in the pool grants casting from
/// a graveyard to other cards (`grep` for `NOT_IN_HAND` waivers in
/// `crates/vocabulary/src/testing/` finds none), so no `MockGame` test reaches it.
/// Fix: make the waiver (or the gate) name the aftermath half's form, so a second
/// effect's waiver admits either half while aftermath's admits only its own.
///
/// A copy of an aftermath spell (707.10, 709.3c) was not cast from a graveyard, so
/// `CastFromZone` is false for it and it is not exiled instead; no card in the pool
/// copies a spell with aftermath (`grep` for copy-a-spell cards finds none naming a
/// split card), so there is no `MockGame` test for it.
#[must_use]
pub fn aftermath() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.127a/aftermath");

fn abilities() -> Vec<terms::Modification> {
    vec![
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
            change: terms::Change::Allow {
                holder: events::Cast::SPELL.into(),
                when: events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER)),
            },
        }),
        // 702.127a: "If this spell was cast from a graveyard, exile it instead of putting
        // it anywhere else any time it would leave the stack."
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::MoveToZone>(),
            change: terms::Change::Instead {
                holder: events::MoveToZone::OBJECT.into(),
                when: (logic::Condition::from(crate::MOVE_TO_ZONE).of(events::MoveToZone::OBJECT))
                    & logic::Condition::ZoneIs(terms::ZoneName::Stack).of(events::MoveToZone::FROM)
                    & !logic::Condition::ZoneIs(terms::ZoneName::Exile).of(events::MoveToZone::TO)
                    & logic::Condition::CastFromZone(terms::ZoneName::Graveyard)
                        .of(events::MoveToZone::OBJECT),
                then: terms::Then::Effects(vec![events::MoveToZone::OBJECT.exile()]),
            },
        }),
    ]
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::aftermath;

    #[test]
    fn test_usage() {
        let keyword = aftermath();
        assert_eq!(keyword.id, terms::KeywordId("702.127a/aftermath"));
        assert_eq!(
            keyword.abilities().len(),
            2,
            "702.127a: the graveyard permission and the exile instead; the zone restriction is the split-half gate"
        );
        let _ = logic::Cost::default();
    }
}
