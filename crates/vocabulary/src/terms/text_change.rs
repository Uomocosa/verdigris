use crate::logic;
use crate::terms;

/// 612.1.
///
/// Some continuous effects change an object’s text. This can apply to any words or symbols
/// printed on that object, but generally affects only that object’s rules text (which appears
/// in its text box) and/or the text that appears in its type line. Such an effect is a
/// text-changing effect.
///
/// # Notes
///
/// A text change on a spell (702.96a overload, 702.148a cleave), held only while `when` holds:
/// overload’s “change its text by replacing all instances of the word ‘target’ with the word
/// ‘each’” and cleave’s “change its text by removing all text found within square brackets in
/// the spell’s rules text”. The printed definition never changes; the spell on the stack has
/// the changed text (`terms::CastForm::considered_definition`, 601.3e).
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TextChange {
    /// “If you chose to pay this spell’s overload cost” (702.96a), “If this spell’s cleave
    /// cost was paid” (702.148a): the cost whose payment changes the text.
    pub when: logic::Condition,
    pub change: terms::TextChangeKind,
}

impl TextChange {
    /// The paid cost `when` reads (“this spell’s overload cost”, 702.96a), as the keyword id
    /// and instance it names, if `when` is a paid-cost condition.
    #[must_use]
    pub fn paid_cost(&self) -> Option<(terms::KeywordId, u32)> {
        fn find(condition: &logic::Condition) -> Option<(terms::KeywordId, u32)> {
            match condition {
                logic::Condition::PaidAlternativeCost(id, instance)
                | logic::Condition::PaidAdditionalCost(id, instance) => Some((*id, *instance)),
                logic::Condition::All(conditions) | logic::Condition::Any(conditions) => {
                    conditions.iter().find_map(find)
                }
                logic::Condition::Of(_, inner)
                | logic::Condition::Each(_, inner)
                | logic::Condition::AnyPlayer(_, inner)
                | logic::Condition::Not(inner)
                | logic::Condition::Bracketed(inner)
                | logic::Condition::CountOf(inner, _) => find(inner),
                _ => None,
            }
        }
        find(&self.when)
    }
}

#[rustfmt::skip]
impl TextChange {
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) { self.when.stamp_paid_instance(id, instance); }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::TextChange;
    use crate::terms::TextChangeKind;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.96a/overload");
        let mut change = TextChange {
            when: logic::Condition::PaidAlternativeCost(id, 0)
                | logic::Condition::PaidAdditionalCost(id, 0),
            change: TextChangeKind::ReplaceAllTargetWithEach,
        };
        assert_eq!(change.paid_cost(), Some((id, 0)));
        change.stamp_paid_instance(id, 2);
        assert_eq!(change.paid_cost(), Some((id, 2)));
        assert_eq!(
            TextChange {
                when: logic::Condition::True,
                change: TextChangeKind::RemoveAllInSquareBrackets,
            }
            .paid_cost(),
            None
        );
    }
}
