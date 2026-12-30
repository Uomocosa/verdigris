use crate::logic;

/// How a permanent may attack in a band (702.22a/b), written `attack_in_a_band()`
/// or `attack_in_a_band_with(quality)`.
///
/// Carried as data, not a rule change: declaring attackers (508.1e, 702.22c) and
/// assigning combat damage (702.22j, 702.22k) read this written ability from the
/// permanent's characteristics, never the keyword's id. `quality: None` is plain
/// banding; `quality: Some(q)` is “bands with other [quality]”.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Banding {
    pub quality: Option<logic::Filter>,
}

impl Banding {
    /// Plain banding (702.22a).
    #[must_use]
    pub const fn plain() -> Self {
        Self { quality: None }
    }

    /// “Bands with other [quality]” (702.22b, 702.22c).
    #[must_use]
    pub const fn bands_with_other(quality: logic::Filter) -> Self {
        Self {
            quality: Some(quality),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::creature;
    use crate::terms;

    use super::Banding;

    #[test]
    fn test_usage() {
        assert_eq!(Banding::plain(), Banding { quality: None });
        assert_eq!(
            Banding::bands_with_other(creature()),
            Banding {
                quality: Some(creature())
            },
            "702.22b: bands with other [quality]"
        );
        assert_eq!(terms::Banding::plain().quality, None);
    }
}
