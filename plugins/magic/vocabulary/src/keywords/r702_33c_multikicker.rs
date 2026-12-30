use crate::keywords;
use crate::prelude::*;

/// 702.33c
///
/// Multikicker is a variant of the kicker ability. “Multikicker [cost]” means “You may pay
/// an additional [cost] any number of times as you cast this spell.” A multikicker cost is a kicker
/// cost.
///
/// # Notes
///
/// Like kicker (702.33a) but `any_number_of_times`: the cost is an ability of the spell
/// (`additional_cost(kicker).may(pay(cost)).any_number_of_times()`), the caster is asked
/// again after each payment until they decline, and each payment is one more entry in
/// the spell's paid marker, so
/// `times_kicked` counts them. The cost uses kicker's cost id (`keywords::r702_33a_kicker::ID`),
/// since a multikicker cost is a kicker cost (702.33c); `was_kicked`/`times_kicked` read
/// every kicker instance (702.33d), so a spell with both kicker and multikicker counts
/// each payment to either (702.33d: “it may be kicked multiple times”). A card whose
/// kicked parts read “enters with [counters] for each time it
/// was kicked” is not modelled yet: 614.1c “enters with” amounts resolve only fixed amounts today
/// (see the `# Notes` in `events::MoveToZone`), so such a card's counters cannot yet be the paid
/// count.
#[keyword(ID)]
pub fn multikicker(cost: logic::Mana) -> logic::Keyword {
    additional_cost(keywords::r702_33a_kicker::ID).may(pay(cost)).any_number_of_times()
}

const ID: terms::KeywordId = terms::KeywordId("702.33c/multikicker");
