use crate::prelude::*;

/// 702.148a
///
/// Cleave is a keyword that represents two static abilities that function while a spell with
/// cleave is on the stack. “Cleave [cost]” means “You may cast this spell by paying [cost] rather
/// than paying its mana cost” and “If this spell’s cleave cost was paid, change its text by
/// removing all text found within square brackets in the spell’s rules text.” Casting a spell for
/// its cleave cost follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.148b Cleave’s second ability is a text-changing effect. See rule 612, “Text-Changing
/// Effects.”
///
/// # Notes
///
/// The cost is an ability of the spell (`YOU.may(pay(mana)).rather_than(MANA_COST)`,
/// from the caster's hand): its mana part locks in at 601.2f like any mana cost. Text in
/// square brackets is data of its own
/// kind: a bracketed quality in a filter is `condition::Bracketed` (`bracketed` below) and a
/// bracketed instruction is a conditional kind gated on `!was_cleaved()` (`bracketed_instruction`
/// below). The second static ability is the text-changing effect below
/// (`if_(cost(ID).was_paid()).change_text(..)`, 702.148b, rule 612). While the spell is on the
/// stack, its considered definition
/// (`terms::CastForm::considered_definition`, 601.3e) carries the changed text: cast for its
/// cleave cost the bracketed parts are removed, cast any other way they are kept with the bracket
/// marker stripped. The printed definition is never changed.
///
/// Scryfall ruling 2021-11-19 (Path of Peril, Fierce Retribution): “If you cast a spell for its
/// cleave cost, that spell doesn't have any of the text in square brackets while it's on the
/// stack.”
#[keyword(ID)]
pub fn cleave(mana: logic::Cost) -> logic::Keyword {
    YOU.may(pay(mana)).rather_than(MANA_COST);
    if_(cost(ID).was_paid()).change_text(remove_all(IN_SQUARE_BRACKETS))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.148a/cleave");

/// “If this spell’s cleave cost was paid” (702.148a), read off this spell's paid marker.
#[must_use]
pub fn was_cleaved() -> logic::Condition {
    cost(ID).was_paid()
}

/// “[quality]” in square brackets (702.148a): the quality holds only while this spell's cleave
/// cost was not paid.
#[must_use]
pub fn bracketed(filter: impl Into<logic::Filter>) -> logic::Filter {
    logic::Filter::from_condition(logic::Condition::Bracketed(Box::new(
        (*filter.into()).clone(),
    )))
}

/// “[instruction]” in square brackets (702.148a): the instruction happens only while this spell's
/// cleave cost was not paid.
#[must_use]
pub fn bracketed_instruction(effect: logic::Effect) -> logic::Effect {
    effect.if_(!was_cleaved())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = cleave(cost![5, W]);
        assert_eq!(keyword.id, ID);
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::AlternativeCost::mana_only(
                ID,
                cost![5, W],
                terms::ZoneName::Hand
            ))
        );
        assert_eq!(
            keyword.abilities(),
            vec![
                terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(
                    Box::new(terms::AlternativeCost::mana_only(
                        ID,
                        cost![5, W],
                        terms::ZoneName::Hand
                    )),
                ))),
                if_(cost(ID).was_paid()).change_text(remove_all(IN_SQUARE_BRACKETS)),
            ]
        );
        assert_eq!(
            if_(cost(ID).was_paid()).change_text(remove_all(IN_SQUARE_BRACKETS)),
            cost(ID).was_paid().change_text(TextChangeKind::RemoveAllInSquareBrackets)
        );
        let card = cards::instant("Fierce Retribution", cost![1, W]).keyword(keyword);
        assert_eq!(
            card.alternative_cast_cost_from(terms::ZoneName::Hand),
            Some(terms::AlternativeCost::mana_only(
                ID,
                cost![5, W],
                terms::ZoneName::Hand
            ))
        );
        assert_eq!(was_cleaved(), cost(ID).was_paid());
        assert_eq!(
            bracketed(attacking()),
            logic::Filter::from_condition(logic::Condition::Bracketed(Box::new(
                (*attacking()).clone()
            )))
        );
        let instruction = bracketed_instruction(draw(1));
        let terms::EffectKind::Conditional { when, then, .. } = &instruction.kind else {
            panic!("a bracketed instruction is conditional");
        };
        assert_eq!(*when, !was_cleaved());
        assert_eq!(**then, terms::EffectKind::Draw(terms::Amount::Fixed(1)));
    }
}
