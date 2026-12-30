use crate::sdk::{RuleCarry, RuleSchedule};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RulePlacement {
    pub id: &'static str,
    pub schedule: RuleSchedule,
    pub carry: RuleCarry,
}

impl RulePlacement {
    pub fn of(id: &str) -> Option<Self> {
        const PLACEMENTS: &[RulePlacement] = &[
            RulePlacement {
                id: "121.1",
                schedule: RuleSchedule::Update,
                carry: RuleCarry::Generic,
            },
            RulePlacement {
                id: "701.17a",
                schedule: RuleSchedule::Update,
                carry: RuleCarry::Mill,
            },
            RulePlacement {
                id: "119.3",
                schedule: RuleSchedule::Update,
                carry: RuleCarry::Generic,
            },
            RulePlacement {
                id: "704.5f",
                schedule: RuleSchedule::StateBasedActions,
                carry: RuleCarry::StateBased("704.5f/zero-toughness"),
            },
            RulePlacement {
                id: "122.3",
                schedule: RuleSchedule::StateBasedActions,
                carry: RuleCarry::Generic,
            },
            RulePlacement {
                id: "704.5j",
                schedule: RuleSchedule::StateBasedActions,
                carry: RuleCarry::StateBased("704.5j/legend-rule"),
            },
            RulePlacement {
                id: "704.5k",
                schedule: RuleSchedule::StateBasedActions,
                carry: RuleCarry::Generic,
            },
            RulePlacement {
                id: "704.5a",
                schedule: RuleSchedule::StateBasedActions,
                carry: RuleCarry::Generic,
            },
        ];
        PLACEMENTS.iter().find(|placement| placement.id == id).copied()
    }
}

#[cfg(test)]
mod tests {
    use crate::sdk::{RuleCarry, RulePlacement, RuleSchedule};

    #[test]
    fn test_usage() {
        let mill = RulePlacement::of("701.17a").unwrap();
        assert_eq!(mill.id, "701.17a");
        assert_eq!(mill.schedule, RuleSchedule::Update);
        assert_eq!(mill.carry, RuleCarry::Mill);
        let legend = RulePlacement::of("704.5j").unwrap();
        assert_eq!(legend.schedule, RuleSchedule::StateBasedActions);
        assert_eq!(legend.carry, RuleCarry::StateBased("704.5j/legend-rule"));
        assert!(RulePlacement::of("999.9").is_none());
    }
}
