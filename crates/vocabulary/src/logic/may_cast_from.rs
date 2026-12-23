use crate::events;
use crate::logic;
use crate::terms;

/// A permission to cast the spell from a zone other than its hand.
///
/// “You may cast this card from your graveyard” is a waiver on `events::cast::NOT_IN_HAND` while
/// the spell is in its caster's `zone`. Built by `THIS.may_be_cast_from(zone)`; `.if_(condition)`
/// adds the condition the spell must also meet (flashback: an instant or sorcery spell).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MayCastFrom {
    pub(crate) zone: terms::OwnedZoneName,
}

#[rustfmt::skip]
impl MayCastFrom {
    /// Permit the cast from the zone only when the spell also meets the condition.
    #[must_use]
    pub fn if_(self, when: logic::Condition) -> terms::Modification { self.build(Some(when)) }
}

impl MayCastFrom {
    fn build(self, when: Option<logic::Condition>) -> terms::Modification {
        let from_zone = events::Cast::SPELL.is_in(self.zone.of(events::Cast::CASTER));
        let when = match when {
            Some(when) => from_zone & when,
            None => from_zone,
        };
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
            change: terms::Change::Allow {
                holder: events::Cast::SPELL.into(),
                when,
            },
        })
    }
}

impl From<MayCastFrom> for terms::Modification {
    fn from(permission: MayCastFrom) -> Self {
        permission.build(None)
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::THIS;
    use crate::events;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        let plain: terms::Modification = THIS.may_be_cast_from(GRAVEYARD).into();
        let from_zone = events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER));
        assert_eq!(
            plain,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
                change: terms::Change::Allow {
                    holder: events::Cast::SPELL.into(),
                    when: from_zone.clone(),
                },
            })
        );
        let conditional = THIS.may_be_cast_from(GRAVEYARD).if_(logic::Condition::True);
        assert_eq!(
            conditional,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
                change: terms::Change::Allow {
                    holder: events::Cast::SPELL.into(),
                    when: from_zone & logic::Condition::True,
                },
            })
        );
    }
}
