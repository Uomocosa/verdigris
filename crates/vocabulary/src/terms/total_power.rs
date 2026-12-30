use derive_more::Deref;

/// The minimum total power of other creatures tapped to pay a tap-others cost
/// (702.122a crew, 702.171a saddle): “Tap any number of other untapped creatures you
/// control with total power N or greater”.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize, serde::Deserialize)]
pub struct TotalPower(pub u32);

#[cfg(test)]
mod tests {
    use super::TotalPower;

    #[test]
    fn test_usage() {
        let total = TotalPower(3);
        assert_eq!(*total, 3);
    }
}
