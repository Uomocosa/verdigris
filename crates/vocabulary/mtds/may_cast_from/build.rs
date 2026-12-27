use crate::events;
use crate::logic;
use crate::terms;

pub fn build(permission: logic::MayCastFrom) -> Option<terms::Modification> {
    let zone = permission.zone?;
    let from_zone = events::Cast::SPELL.is_in(zone.of(events::Cast::CASTER));
    let when = match permission.when {
        Some(when) => from_zone & when,
        None => from_zone,
    };
    Some(terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
        change: terms::Change::Allow {
            holder: events::Cast::SPELL.into(),
            when,
        },
    }))
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::THIS;
    use crate::events;
    use crate::terms;

    use super::build;

    #[test]
    fn test_usage() {
        assert_eq!(
            build(THIS.may_be_cast_from(GRAVEYARD)),
            Some(terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
                change: terms::Change::Allow {
                    holder: events::Cast::SPELL.into(),
                    when: events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER)),
                },
            }))
        );
        assert_eq!(
            build(THIS.may_be_cast()),
            None,
            "702.162a: no zone named, no waiver"
        );
    }
}
