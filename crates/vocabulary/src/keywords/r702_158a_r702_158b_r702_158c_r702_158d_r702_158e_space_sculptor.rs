use crate::prelude::*;

/// 702.158a One card (Space Beleren) has the space sculptor ability. This keyword ability
/// causes creatures to gain sector designations.
///
/// 702.158b
///
/// A sector designation is a designation a permanent can have. The sector
/// designations are alpha sector, beta sector, and gamma sector. Only permanents can have a
/// sector designation. Once a permanent gets a sector designation, it keeps it until no
/// player controls a permanent with space sculptor or an ability whose source has space
/// sculptor. A sector designation is not part of the permanent’s copiable values.
///
/// 702.158c Any time a permanent with space sculptor and any creatures without a sector
/// designation are on the battlefield at the same time, each player who controls one or more
/// of those creatures and doesn’t control a permanent with space sculptor chooses a sector
/// designation for each of those creatures they control. Then, each other player who controls
/// one or more of those creatures chooses a sector designation for each of those creatures
/// they control. This is a state-based action (see rule 704.5u).
///
/// 702.158d Some abilities include an instruction to choose a sector along with an instruction
/// to perform an action on each creature in that sector. To do this, choose one of the three
/// sector designations, then perform that action on each creature with that sector
/// designation.
///
/// 702.158e Two permanents are in the same sector if each has the same sector designation.
///
/// # Notes
///
/// Space sculptor is a marker keyword here: `r704_5u_sector_designations` runs 702.158c and
/// removes every sector designation while no permanent with space sculptor is controlled
/// (702.158b). Sector designations are `Designations`, never characteristics, so they are not
/// copiable (702.158b); a copy of a designated creature has none and is assigned one when
/// the action next runs.
///
/// Space Beleren's loyalty abilities are not modelled: planeswalker loyalty activations have
/// no fixture yet (Tamiyo, Compleated Sage likewise carries none), and the +1's “can be
/// blocked this turn only by creatures in the same sector” needs a same-sector blocking
/// restriction no condition atom can say today (702.158e). The −1 and −5 (702.158d, “choose a
/// sector”) wait for those.
#[must_use]
pub fn space_sculptor() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.158/space-sculptor");

/// 702.158b
///
/// A sector designation is a designation a permanent can have. The sector
/// designations are alpha sector, beta sector, and gamma sector. Only permanents can have a
/// sector designation. Once a permanent gets a sector designation, it keeps it until no
/// player controls a permanent with space sculptor or an ability whose source has space
/// sculptor. A sector designation is not part of the permanent’s copiable values.
pub const ALPHA_SECTOR: terms::Designation = terms::Designation("702.158b/alpha-sector");

/// Beta sector (702.158b).
pub const BETA_SECTOR: terms::Designation = terms::Designation("702.158b/beta-sector");

/// Gamma sector (702.158b).
pub const GAMMA_SECTOR: terms::Designation = terms::Designation("702.158b/gamma-sector");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::{ALPHA_SECTOR, BETA_SECTOR, GAMMA_SECTOR, space_sculptor};

    #[test]
    fn test_usage() {
        assert_eq!(
            space_sculptor().id,
            terms::KeywordId("702.158/space-sculptor")
        );
        assert_eq!(
            space_sculptor().abilities(),
            Vec::<terms::Modification>::new()
        );
        assert_ne!(ALPHA_SECTOR, BETA_SECTOR);
        assert_ne!(BETA_SECTOR, GAMMA_SECTOR);
    }
}
