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
/// 107.4e: “Each one represents a cost that can be paid in one of two ways” — when both
/// colours are in the pool the payer chooses which one pays {W/B} (`wait_for_payment` asks,
/// `r608_2c`); with only one of the colours in the pool, that colour pays.
#[keyword("702.101/extort")]
pub fn extort() -> logic::Keyword {
    whenever(YOU.cast(spell()), |_| {
        YOU.may(pay(cost![W / B]))
            .then(|_| each(OPPONENT).lose_life(1).then(|lost| YOU.gain_life(lost.total())))
    })
}
