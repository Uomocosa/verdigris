use crate::prelude::*;

/// 702.22a
///
/// Banding is a static ability that modifies the rules for combat.
///
/// 702.22b “Bands with other” is a special form of banding. If an effect causes a permanent to lose
/// banding, the permanent loses all “bands with other” abilities as well.
///
/// # Notes
///
/// The line below writes plain banding (`attack_in_a_band()`); `bands_with_other(quality)`
/// below writes the special form. Both are carried as data (`terms::Banding`) and read
/// from the permanent's characteristics by the combat rules that use them: the band
/// composition refused at 508.1e (`validate_attackers_in_bands`, 702.22c), the
/// defending player's choice of division when the attacker is blocked by a banding
/// creature (702.22j) and the active player's choice when a blocker blocks a banding
/// creature (702.22k), both in `r510_1`. Bands blocked as a group (702.22h/i) are
/// performed by `r702_22h_r702_22i_banding`, which reads the announced `Band`, not
/// this ability. 702.22m: multiple instances of banding, and of “bands with other” of
/// the same kind, are redundant (`redundant` on both keywords below).
///
/// 702.22b’s second sentence is not covered: “If an effect causes a permanent to lose
/// banding, the permanent loses all “bands with other” abilities as well.” Losing
/// plain banding (`LoseKeyword(banding())`) leaves a written `bands_with_other`
/// ability in the permanent's characteristics, so a creature that lost banding can
/// still form and divide for a quality band. No test card makes a creature lose
/// banding (grep for `banding` in `plugins/magic/vocabulary/src/testing/cards/` and
/// `crates/rule-engine/src/testing/cards/` finds only Benalish Hero, which has it).
///
/// 702.22e’s “even if something later removes banding or “bands with other” from one
/// or more of the creatures in the band” holds for the band itself (the announced
/// `Band` lasts for the rest of combat), but 702.22j/k above read the banding a
/// creature has when damage is assigned, recorded in `r510_1`’s `# Notes`.
#[keyword("702.22/banding", redundant)]
pub fn banding() -> logic::Keyword {
    attack_in_a_band()
}

/// 702.22b “Bands with other” is a special form of banding.
///
/// “Bands with other [quality]” means the permanent may attack in a band (702.22c:
/// “They may also declare that one or more attacking [quality] creatures with “bands
/// with other [quality]” and any number of other attacking [quality] creatures are
/// all in a band”), and it reroutes combat damage assignment under 702.22j/k’s
/// second clause when it blocks or is blocked alongside another [quality] creature.
const BANDS_WITH_OTHER_ID: terms::KeywordId = terms::KeywordId("702.22/bands-with-other");

#[keyword(BANDS_WITH_OTHER_ID, redundant)]
pub fn bands_with_other(quality: logic::Filter) -> logic::Keyword {
    attack_in_a_band_with(quality)
}
