use crate::prelude::*;

/// 702.156a
///
/// Ravenous is a keyword found on some creature cards with {X} in their mana cost. Ravenous
/// represents both a replacement effect and a triggered ability. “Ravenous” means “This
/// permanent enters with X +1/+1 counters on it” and “When this permanent enters, if X is 5
/// or more, draw a card.” See rule 107.3m.
///
/// # Notes
///
/// The replacement is the ordinary `enters_with` of 614.1c, with the count
/// `chosen_variable(X)`: the value of X announced as the spell was cast (601.2b), recorded
/// on the spell (`stack::ChosenX`) and resolved by the 614 pipeline when the move is
/// replaced, as 107.3m requires: “If an object’s enters-the-battlefield triggered ability
/// or replacement effect refers to X, and the spell that became that object as it resolved
/// had a value of X chosen for any of its costs, the value of X for that ability is the
/// same as the value of X for that spell, although the value of X for that permanent is
/// 0.” The triggered ability reads the same value back through the look-back to the spell
/// that became this permanent (`Condition::ChosenVariable`). A permanent put onto the
/// battlefield without being cast has no announced value, so X is 0: no counters and no draw.
#[must_use]
pub fn ravenous() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.156/ravenous");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        enters_with(chosen_variable(terms::VariableName::X) * PLUS_ONE_PLUS_ONE),
        when(
            THIS.provided(ENTER).if_(
                logic::Condition::ChosenVariable(terms::VariableName::X, at_least(5)).of(THIS)
            ),
            |_| draw(1)
        )
    ]
}
