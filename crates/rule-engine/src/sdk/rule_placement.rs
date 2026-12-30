use crate::sdk::{RuleCarry, RuleSchedule};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RulePlacement {
    pub id: &'static str,
    pub schedule: RuleSchedule,
    pub carry: RuleCarry,
}

const PLACEMENTS: &[(&str, RuleSchedule, RuleCarry)] = &[
    ("117.4", RuleSchedule::Update, RuleCarry::Generic),
    ("608.2a", RuleSchedule::Update, RuleCarry::Generic),
    ("608.2b", RuleSchedule::Update, RuleCarry::Generic),
    ("608.2c", RuleSchedule::Update, RuleCarry::Generic),
    ("701.10a", RuleSchedule::Update, RuleCarry::Generic),
    ("511.2", RuleSchedule::Update, RuleCarry::Generic),
    ("119.5", RuleSchedule::Update, RuleCarry::Generic),
    ("611.2a", RuleSchedule::Update, RuleCarry::Generic),
    ("120.3", RuleSchedule::Update, RuleCarry::Generic),
    ("120.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("120.3e", RuleSchedule::Update, RuleCarry::Generic),
    ("500.8", RuleSchedule::Update, RuleCarry::Generic),
    ("500.7", RuleSchedule::Update, RuleCarry::Generic),
    ("701.3", RuleSchedule::Update, RuleCarry::Generic),
    ("701.12d", RuleSchedule::Update, RuleCarry::Generic),
    ("121.1", RuleSchedule::Update, RuleCarry::Generic),
    ("701.17a", RuleSchedule::Update, RuleCarry::Mill),
    ("119.3", RuleSchedule::Update, RuleCarry::Generic),
    ("701.9b", RuleSchedule::Update, RuleCarry::Generic),
    ("701.9a", RuleSchedule::Update, RuleCarry::Generic),
    ("701.21a", RuleSchedule::Update, RuleCarry::Generic),
    ("608.2d", RuleSchedule::Update, RuleCarry::Generic),
    ("701.23a", RuleSchedule::Update, RuleCarry::Generic),
    ("701.24a", RuleSchedule::Update, RuleCarry::Generic),
    ("701.13a", RuleSchedule::Update, RuleCarry::Generic),
    ("608.2g", RuleSchedule::Update, RuleCarry::Generic),
    ("701.20e", RuleSchedule::Update, RuleCarry::Generic),
    ("401.4", RuleSchedule::Update, RuleCarry::Generic),
    ("701.20a", RuleSchedule::Update, RuleCarry::Generic),
    ("702.88a", RuleSchedule::Update, RuleCarry::Generic),
    ("702.35a", RuleSchedule::Update, RuleCarry::Generic),
    ("701.19a", RuleSchedule::Update, RuleCarry::Generic),
    ("701.6a", RuleSchedule::Update, RuleCarry::Generic),
    ("701.26a", RuleSchedule::Update, RuleCarry::Generic),
    ("707.10", RuleSchedule::Update, RuleCarry::Generic),
    ("510.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("608.2n", RuleSchedule::Update, RuleCarry::Generic),
    ("608.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("729.2", RuleSchedule::Update, RuleCarry::Generic),
    ("701.7a", RuleSchedule::Update, RuleCarry::Generic),
    ("103.6a", RuleSchedule::Update, RuleCarry::Generic),
    ("608.3e", RuleSchedule::Update, RuleCarry::Generic),
    ("103.6", RuleSchedule::Update, RuleCarry::Generic),
    ("103.8", RuleSchedule::Update, RuleCarry::Generic),
    ("103.8a", RuleSchedule::Update, RuleCarry::Generic),
    ("104.3", RuleSchedule::Update, RuleCarry::Generic),
    ("104.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("104.5", RuleSchedule::Update, RuleCarry::Generic),
    ("106.4", RuleSchedule::Update, RuleCarry::Generic),
    ("116.2b", RuleSchedule::Update, RuleCarry::Generic),
    ("116.2f", RuleSchedule::Update, RuleCarry::Generic),
    ("116.2g", RuleSchedule::Update, RuleCarry::Generic),
    ("116.2h", RuleSchedule::Update, RuleCarry::Generic),
    ("116.2j", RuleSchedule::Update, RuleCarry::Generic),
    ("116.2k", RuleSchedule::Update, RuleCarry::Generic),
    ("117.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("117.5", RuleSchedule::Update, RuleCarry::Generic),
    ("119.4", RuleSchedule::Update, RuleCarry::Generic),
    ("302.6", RuleSchedule::Update, RuleCarry::Generic),
    ("305.1", RuleSchedule::Update, RuleCarry::Generic),
    ("305.6", RuleSchedule::Update, RuleCarry::Generic),
    ("404.1", RuleSchedule::Update, RuleCarry::Generic),
    ("404.3", RuleSchedule::Update, RuleCarry::Generic),
    ("500.1", RuleSchedule::Update, RuleCarry::Generic),
    ("500.2", RuleSchedule::Update, RuleCarry::Generic),
    ("500.3", RuleSchedule::Update, RuleCarry::Generic),
    ("500.4", RuleSchedule::Update, RuleCarry::Generic),
    ("500.5", RuleSchedule::Update, RuleCarry::Generic),
    ("502.1", RuleSchedule::Update, RuleCarry::Generic),
    ("502.2", RuleSchedule::Update, RuleCarry::Generic),
    ("502.3", RuleSchedule::Update, RuleCarry::Generic),
    ("504.1", RuleSchedule::Update, RuleCarry::Generic),
    ("506.1", RuleSchedule::Update, RuleCarry::Generic),
    ("506.2", RuleSchedule::Update, RuleCarry::Generic),
    ("506.4", RuleSchedule::Update, RuleCarry::Generic),
    ("506.5", RuleSchedule::Update, RuleCarry::Generic),
    ("507.1", RuleSchedule::Update, RuleCarry::Generic),
    ("508.1a", RuleSchedule::Update, RuleCarry::Generic),
    ("508.1f", RuleSchedule::Update, RuleCarry::Generic),
    ("508.1g", RuleSchedule::Update, RuleCarry::Generic),
    ("508.1k", RuleSchedule::Update, RuleCarry::Generic),
    ("508.8", RuleSchedule::Update, RuleCarry::Generic),
    ("509.1a", RuleSchedule::Update, RuleCarry::Generic),
    ("509.1g", RuleSchedule::Update, RuleCarry::Generic),
    ("509.1h", RuleSchedule::Update, RuleCarry::Generic),
    ("509.1i", RuleSchedule::Update, RuleCarry::Generic),
    ("509.3b", RuleSchedule::Update, RuleCarry::Generic),
    ("509.3g", RuleSchedule::Update, RuleCarry::Generic),
    ("510.1", RuleSchedule::Update, RuleCarry::Generic),
    ("510.4", RuleSchedule::Update, RuleCarry::Generic),
    ("511.3", RuleSchedule::Update, RuleCarry::Generic),
    ("514.1", RuleSchedule::Update, RuleCarry::Generic),
    ("514.2", RuleSchedule::Update, RuleCarry::Generic),
    ("514.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("601.2a", RuleSchedule::Update, RuleCarry::Generic),
    ("601.2c", RuleSchedule::Update, RuleCarry::Generic),
    ("601.2e", RuleSchedule::Update, RuleCarry::Generic),
    ("601.2f", RuleSchedule::Update, RuleCarry::Generic),
    ("601.2g", RuleSchedule::Update, RuleCarry::Generic),
    ("601.2h", RuleSchedule::Update, RuleCarry::Generic),
    ("601.2i", RuleSchedule::Update, RuleCarry::Generic),
    ("602.2", RuleSchedule::Update, RuleCarry::Generic),
    ("603.3", RuleSchedule::Update, RuleCarry::Generic),
    ("603.3b", RuleSchedule::Update, RuleCarry::Generic),
    ("603.4", RuleSchedule::Update, RuleCarry::Generic),
    ("603.7", RuleSchedule::Update, RuleCarry::Generic),
    ("605.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("611.3a", RuleSchedule::Update, RuleCarry::Generic),
    ("613.1b", RuleSchedule::Update, RuleCarry::Generic),
    ("701.26b", RuleSchedule::Update, RuleCarry::Generic),
    ("702.171b", RuleSchedule::Update, RuleCarry::Generic),
    ("702.22h", RuleSchedule::Update, RuleCarry::Generic),
    ("702.26b", RuleSchedule::Update, RuleCarry::Generic),
    ("702.26c", RuleSchedule::Update, RuleCarry::Generic),
    ("714.3b", RuleSchedule::Update, RuleCarry::Generic),
    ("717.4", RuleSchedule::Update, RuleCarry::Generic),
    ("730.1", RuleSchedule::Update, RuleCarry::Generic),
    ("800.4a", RuleSchedule::Update, RuleCarry::Generic),
    ("903.8", RuleSchedule::Update, RuleCarry::Generic),
    (
        "704.5f",
        RuleSchedule::StateBasedActions,
        RuleCarry::StateBased("704.5f/zero-toughness"),
    ),
    ("122.3", RuleSchedule::StateBasedActions, RuleCarry::Generic),
    (
        "704.5j",
        RuleSchedule::StateBasedActions,
        RuleCarry::StateBased("704.5j/legend-rule"),
    ),
    (
        "704.5k",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5a",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    ("704.3", RuleSchedule::StateBasedActions, RuleCarry::Generic),
    (
        "704.5b",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5c",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5d",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5e",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5g",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5h",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5m",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5n",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5q",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "704.5u",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    ("714.4", RuleSchedule::StateBasedActions, RuleCarry::Generic),
    (
        "903.10a",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    (
        "903.9a",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
    ),
    ("702.145d", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.145g", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.145c", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.145f", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.131b", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("701.8a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("120.6", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("400.6", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("729.3", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("122.6", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.112b", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("701.52a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("607.2a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.95a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("708.2a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("701.27a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("701.28a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("708.8", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.179d", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("121.4", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("104.2a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("104.3", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("104.2", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("104.4a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("104.5", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("104.1", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("400.7a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.151b", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("611.3a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("613.1", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("400.7j", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("603.2", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("603.6c", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("603.6", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.140d", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("119.9", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("121.1", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("701.17a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.94a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.62a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("701.51a", RuleSchedule::SettleEvents, RuleCarry::Generic),
    ("702.95e", RuleSchedule::SettleEvents, RuleCarry::Generic),
];

impl RulePlacement {
    pub fn of(id: &str) -> Option<Self> {
        PLACEMENTS.iter().find(|(known_id, ..)| *known_id == id).map(
            |(known_id, schedule, carry)| Self {
                id: known_id,
                schedule: *schedule,
                carry: *carry,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::sdk::{RuleCarry, RulePlacement, RuleSchedule};

    #[test]
    fn test_usage() {
        let mill = RulePlacement::of("701.17a").unwrap();
        assert_eq!(mill.schedule, RuleSchedule::Update);
        assert_eq!(mill.carry, RuleCarry::Mill);
        let legend = RulePlacement::of("704.5j").unwrap();
        assert_eq!(legend.schedule, RuleSchedule::StateBasedActions);
        assert_eq!(legend.carry, RuleCarry::StateBased("704.5j/legend-rule"));
        let settle = RulePlacement::of("400.6").unwrap();
        assert_eq!(settle.schedule, RuleSchedule::SettleEvents);
        assert_eq!(settle.carry, RuleCarry::Generic);
        let lethal_damage = RulePlacement::of("704.5g").unwrap();
        assert_eq!(lethal_damage.schedule, RuleSchedule::StateBasedActions);
        assert_eq!(lethal_damage.carry, RuleCarry::Generic);
        assert_eq!(
            RulePlacement::of("500.1").map(|placement| placement.schedule),
            Some(RuleSchedule::Update)
        );
        assert!(RulePlacement::of("603.3d").is_none());
        assert!(RulePlacement::of("999.9").is_none());
    }
}
