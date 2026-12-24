use crate::prelude::*;

/// 702.123a Fabricate is a triggered ability. “Fabricate N” means “When this permanent enters,
/// you may put N +1/+1 counters on it. If you don’t, create N 1/1 colorless Servo artifact
/// creature tokens.”
///
/// # Restates
///
/// 702.123b If a permanent has multiple instances of fabricate, each triggers separately.
///
/// # Notes
///
/// 702.123b: each instance is its own triggered ability of the same object, so each is asked
/// and resolved separately.
///
/// 608.2d: once the permanent has left the battlefield, putting the counters on it is
/// impossible (122.6), so the yes option is not offered and the Servos are created. Scryfall
/// (Glint-Sleeve Artisan, 2016-09-20): "If you can't put +1/+1 counters on the creature for any
/// reason as fabricate resolves (for instance, if it's no longer on the battlefield), you just
/// create Servo tokens."
#[must_use]
pub fn fabricate(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n)).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.123/fabricate");

/// 702.123a: "1/1 colorless Servo artifact creature".
#[must_use]
pub(crate) fn servo_token() -> logic::CardDefinition {
    cards::token([]).artifact().creature(pt!(1, 1)).subtype(SERVO)
}

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![when(THIS.provided(ENTER), |_| {
        YOU.may(put_counters(n * PLUS_ONE_PLUS_ONE).on(THIS)).otherwise(creates(n, servo_token))
    })]
}
