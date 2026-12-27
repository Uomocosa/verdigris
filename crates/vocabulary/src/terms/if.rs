use crate::logic;
use crate::terms;
use derive_more::Deref;

/// The objects or condition an ability is gated on.
///
/// The objects a replacement effect watches, or the condition a text-changing effect holds
/// while (`if_(..).change_text(..)`, 612; a `logic::Condition` reads as the filter asking
/// it, `logic::Filter`).
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct If(pub terms::All);

#[rustfmt::skip]
impl If {
    #[must_use]
    pub fn would<E: logic::event::Event + logic::RoleSet>(self, definition: logic::Definition<E>) -> logic::Would<E> {
        logic::Would::of(&*self, definition)
    }

    /// 612: “change its text” while this condition holds, as a text-changing ability.
    #[must_use]
    pub fn change_text(self, change: terms::TextChangeKind) -> terms::Modification {
        logic::Condition::from((**self).clone()).change_text(change)
    }


    /// 702.103b: “it becomes [type line]” while this condition holds (a cost was paid),
    /// as a static ability functioning on the stack. `CastForm::considered_definition`
    /// (601.3e) reads what was written here; no other rule applies it.
    #[must_use]
    pub fn becomes(self, line: impl Into<logic::TypeLine>) -> IfBecomes {
        IfBecomes::gated(logic::Condition::from((**self).clone()), line.into())
    }
}

/// “If [condition], it becomes [type line]” (`If::becomes`), read by
/// `CastForm::considered_definition` (601.3e) when the named cost was paid.
///
/// Its two statics function only on the stack, so the layers never apply them to a
/// permanent: 702.103b’s lasting half (“the permanent it becomes … will be a bestowed
/// Aura”) is the `Bestowed` state’s considered definition, as it is today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfBecomes {
    when: logic::Condition,
    line: logic::TypeLine,
}

impl IfBecomes {
    const fn gated(when: logic::Condition, line: logic::TypeLine) -> Self {
        Self { when, line }
    }

    /// “… and gains [ability]” (702.103b: “gains enchant creature”): the type change
    /// and the gained ability, both while the condition holds.
    #[must_use]
    pub fn gains(self, ability: impl Into<logic::Ability>) -> Vec<terms::Modification> {
        let gains = self.on_stack(ability.into().gain_layered());
        vec![self.becomes_modification(), gains]
    }

    fn becomes_modification(&self) -> terms::Modification {
        let retention = self.line.becomes_retention();
        self.on_stack(terms::Layered::BecomeTypes {
            supertypes: self.line.supertypes.clone(),
            types: self.line.types.clone(),
            subtypes: self.line.subtypes.clone(),
            retention,
        })
    }

    fn on_stack(&self, layered: terms::Layered) -> terms::Modification {
        terms::Modification::Continuous(Box::new(terms::Continuous {
            filter: logic::Filter::source(),
            modification: terms::Modification::Characteristic(layered),
            as_long_as: Some(self.when.clone()),
            functions_in: Some(terms::ZoneName::Stack),
            pair: None,
        }))
    }
}

impl terms::IntoModifications for IfBecomes {
    fn into_modifications(self) -> Vec<terms::Modification> {
        vec![self.becomes_modification()]
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::If;

    #[test]
    fn test_usage() {
        let if_paid = If(terms::All(logic::Filter::from_condition(
            logic::Condition::True,
        )));
        assert_eq!(
            if_paid.change_text(terms::TextChangeKind::RemoveAllInSquareBrackets),
            logic::Condition::True.change_text(terms::TextChangeKind::RemoveAllInSquareBrackets)
        );
    }
}
