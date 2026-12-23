use crate::prelude::*;

/// 702.159a
///
/// Visit is a keyword ability found on Attraction cards (see rule 717). “Visit —
/// [Effect]” means “Whenever you roll to visit your Attractions, if the result is equal to a
/// number that is lit up on this Attraction, [effect].” See rule 701.52, “Roll to Visit Your
/// Attractions.”
///
/// # See also
///
/// 702.159b Some Attractions instruct a player to “claim the prize,” followed by a second
/// paragraph that starts with the word “Prize” and a long dash. This text is part of its
/// visit ability. To claim the prize of an Attraction, perform the actions listed after the
/// long dash.
///
/// # Notes
///
/// The lit-up numbers are printed per Attraction printing (717.1: “multiple Attraction cards
/// with the same English name may have different numbers lit up”), so the card passes its own
/// printing's numbers: `visit([2, 6], draw(1))` is Information Booth 218a. “Claim the prize”
/// (702.159b) is part of the visit ability's own effect text on the card, not a second
/// ability here; no fixture claims a prize yet.
#[must_use]
pub fn visit<const N: usize>(
    lit_numbers: [u32; N],
    effect: impl Into<logic::Effect>,
) -> logic::Keyword {
    let effect = effect.into();
    logic::Keyword::from_params(ID, (lit_numbers, effect), |(lit_numbers, effect)| {
        abilities(*lit_numbers, effect.clone())
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.159/visit");

fn abilities<const N: usize>(
    lit_numbers: [u32; N],
    effect: logic::Effect,
) -> Vec<terms::Modification> {
    let lit_up = logic::Condition::Any(
        lit_numbers
            .iter()
            .map(|number| {
                events::RollToVisit::RESULT
                    .is_amount(exactly(i32::try_from(*number).unwrap_or(i32::MAX)))
            })
            .collect(),
    );
    modifications![whenever(THIS.provided(VISIT).if_(lit_up), move |_| effect)]
}

#[cfg(test)]
mod tests {
    use crate::VISIT;
    use crate::card_text::{draw, exactly};
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::visit;

    #[test]
    fn test_usage() {
        let keyword = visit([2, 6], draw(1));
        assert_eq!(keyword.id, terms::KeywordId("702.159/visit"));
        let abilities = keyword.abilities();
        assert_eq!(abilities.len(), 1);
        let Some(terms::Modification::Triggered(triggered)) = abilities.first() else {
            panic!("visit is a triggered ability");
        };
        assert_eq!(
            triggered.intervening_if,
            Some(logic::Condition::Any(vec![
                events::RollToVisit::RESULT.is_amount(exactly(2)),
                events::RollToVisit::RESULT.is_amount(exactly(6)),
            ]))
        );
        let terms::TriggerEvent::Provided { definition, .. } = &triggered.event else {
            panic!("visit triggers on the VISIT definition");
        };
        assert_eq!(definition.named(), VISIT.named());
    }
}
