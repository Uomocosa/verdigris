use crate::prelude::*;

/// 702.101a Extort is a triggered ability. “Extort” means “Whenever you cast a spell, you may
/// pay {W/B}. If you do, each opponent loses 1 life and you gain life equal to the total life
/// lost this way.”
///
/// # Restates
///
/// 702.101b If a permanent has multiple instances of extort, each triggers separately.
///
/// # Notes
///
/// {W/B} is paid by a resolution choice, not by a hybrid `Cost` (`logic::Cost::plus` rejects
/// `ManaSymbol::Hybrid`): the trigger first offers to pay one white mana and, on a no, one
/// black mana. Either colour pays the hybrid (107.4e: “A hybrid symbol such as {W/U} can be
/// paid with either white or blue mana”), but with both colours available the choice is asked
/// in two steps where the CR asks one “you may pay {W/B}”.
///
/// The gain is the number of opponents, not the life actually lost: “you gain life equal to
/// the total life lost this way” is approximated by counting the other players. A card that
/// stops an opponent's life changing (Platinum Emperion; Scryfall ruling 2024-01-12 on Basilica
/// Screecher: “you won't gain any life”) would still be gained from here. No test card in the
/// pool stops life changing, so this rarer case has no test.
#[must_use]
pub fn extort() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.101/extort");

fn abilities() -> Vec<terms::Modification> {
    let nothing = logic::Effect::from_kind(terms::EffectKind::Nothing);
    let paid_with_black = paid(cost![B]).otherwise(nothing);
    modifications![whenever(YOU.cast(spell()), |_| {
        YOU.may(paid(cost![W])).otherwise(YOU.may(paid_with_black))
    })]
}

fn paid(cost: logic::Cost) -> logic::Effect {
    YOU.pay(cost).then(|_| {
        each(OPPONENT).lose_life(1).then(|_| {
            gain_life(terms::Amount::Minus(
                Box::new(terms::Amount::Count(Box::new(player()))),
                1,
            ))
        })
    })
}
