use crate::terms;

/// The sector designations a permanent with space sculptor causes creatures to
/// gain (702.158b, 702.158c).
///
/// A sector designation is not part of the permanent's copiable values
/// (702.158b), so it is held as a designation on the creature, never as a
/// characteristic. The state-based action of 704.5u reads this written list
/// from the sculptor's characteristics, never the keyword's id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SectorChoice {
    pub sectors: Vec<terms::Designation>,
}

impl SectorChoice {
    /// The sector designations to choose among for each creature without one.
    #[must_use]
    pub const fn new(sectors: Vec<terms::Designation>) -> Self {
        Self { sectors }
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::SectorChoice;

    #[test]
    fn test_usage() {
        let alpha = terms::Designation("test/alpha-sector");
        let choice = SectorChoice::new(vec![alpha]);
        assert_eq!(choice.sectors, vec![alpha]);
    }
}
