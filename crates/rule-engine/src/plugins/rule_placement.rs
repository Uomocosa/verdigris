use magic_vocabulary::logic::Step;

use crate::plugins::{RuleCarry, RuleSchedule};

const NOT_ONLY_A_GAME_CHECK: &[&str] = &["122.3", "704.3", "704.5u", "903.10a"];

type PlacementRow = (
    &'static str,
    RuleSchedule,
    RuleCarry,
    &'static [(&'static str, RuleSchedule)],
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RulePlacement {
    pub id: &'static str,
    pub schedule: RuleSchedule,
    pub carry: RuleCarry,
    pub places: &'static [(&'static str, RuleSchedule)],
}

const PLACEMENTS: &[PlacementRow] = &[
    (
        "117.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("117.4", RuleSchedule::Update)],
    ),
    (
        "608.2a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.2a", RuleSchedule::Update)],
    ),
    (
        "608.2b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.2b", RuleSchedule::Update)],
    ),
    (
        "608.2c",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.2c", RuleSchedule::Update)],
    ),
    (
        "701.10a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.10a", RuleSchedule::Update)],
    ),
    (
        "511.2",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("511.2", RuleSchedule::Update)],
    ),
    (
        "119.5",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("119.5", RuleSchedule::Update)],
    ),
    (
        "611.2a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("611.2a", RuleSchedule::Update)],
    ),
    (
        "120.3",
        RuleSchedule::Update,
        RuleCarry::Performed("damage"),
        &[("120.3", RuleSchedule::Update)],
    ),
    (
        "120.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("120.3a", RuleSchedule::Update)],
    ),
    (
        "120.3c",
        RuleSchedule::Update,
        RuleCarry::GameAndEvents("120.3c/damage-to-a-planeswalker", "damage"),
        &[("120.3c", RuleSchedule::Update)],
    ),
    (
        "120.3e",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("120.3e", RuleSchedule::Update)],
    ),
    (
        "500.8",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("500.8", RuleSchedule::Update)],
    ),
    (
        "500.7",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("500.7", RuleSchedule::Update)],
    ),
    (
        "701.3",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.3", RuleSchedule::Update)],
    ),
    (
        "701.12d",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.12d", RuleSchedule::Update)],
    ),
    (
        "121.1",
        RuleSchedule::Update,
        RuleCarry::Performed("draw"),
        &[("121.1", RuleSchedule::Update)],
    ),
    (
        "701.17a",
        RuleSchedule::Update,
        RuleCarry::Performed("mill"),
        &[("701.17a", RuleSchedule::Update)],
    ),
    (
        "119.3",
        RuleSchedule::Update,
        RuleCarry::Performed("life"),
        &[("119.3", RuleSchedule::Update)],
    ),
    (
        "701.9b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.9b", RuleSchedule::Update)],
    ),
    (
        "701.9a",
        RuleSchedule::Update,
        RuleCarry::Performed("discard"),
        &[("701.9a", RuleSchedule::Update)],
    ),
    (
        "701.21a",
        RuleSchedule::Update,
        RuleCarry::Performed("sacrifice"),
        &[("701.21a", RuleSchedule::Update)],
    ),
    (
        "608.2d",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.2d", RuleSchedule::Update)],
    ),
    (
        "701.23a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.23a", RuleSchedule::Update)],
    ),
    (
        "701.24a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.24a", RuleSchedule::Update)],
    ),
    (
        "701.13a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.13a", RuleSchedule::Update)],
    ),
    (
        "608.2g",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.2g", RuleSchedule::Update)],
    ),
    (
        "701.20e",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.20e", RuleSchedule::Update)],
    ),
    (
        "401.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("401.4", RuleSchedule::Update)],
    ),
    (
        "701.20a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.20a", RuleSchedule::Update)],
    ),
    (
        "702.88a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("702.88a", RuleSchedule::Update)],
    ),
    (
        "702.35a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("702.35a", RuleSchedule::Update)],
    ),
    (
        "701.19a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.19a", RuleSchedule::Update)],
    ),
    (
        "701.6a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.6a", RuleSchedule::Update)],
    ),
    (
        "701.26a",
        RuleSchedule::Update,
        RuleCarry::Performed("tap"),
        &[("701.26a", RuleSchedule::Update)],
    ),
    (
        "707.10",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("707.10", RuleSchedule::Update)],
    ),
    (
        "510.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("510.3a", RuleSchedule::Update)],
    ),
    (
        "608.2n",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.2n", RuleSchedule::Update)],
    ),
    (
        "608.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.3a", RuleSchedule::Update)],
    ),
    (
        "729.2",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("729.2", RuleSchedule::Update)],
    ),
    (
        "701.7a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("701.7a", RuleSchedule::Update)],
    ),
    (
        "103.6a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("103.6a", RuleSchedule::Update)],
    ),
    (
        "608.3e",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("608.3e", RuleSchedule::Update)],
    ),
    (
        "103.6",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("103.6", RuleSchedule::Update)],
    ),
    (
        "103.8",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("103.8", RuleSchedule::Update)],
    ),
    (
        "103.8a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("103.8a", RuleSchedule::Update)],
    ),
    (
        "104.3",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("104.3", RuleSchedule::Update)],
    ),
    (
        "104.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("104.3a", RuleSchedule::Update)],
    ),
    (
        "104.5",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("104.5", RuleSchedule::Update)],
    ),
    (
        "106.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("106.4", RuleSchedule::Update)],
    ),
    (
        "116.2b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("116.2b", RuleSchedule::Update)],
    ),
    (
        "116.2f",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("116.2f", RuleSchedule::Update)],
    ),
    (
        "116.2g",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("116.2g", RuleSchedule::Update)],
    ),
    (
        "116.2h",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("116.2h", RuleSchedule::Update)],
    ),
    (
        "116.2j",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("116.2j", RuleSchedule::Update)],
    ),
    (
        "116.2k",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("116.2k", RuleSchedule::Update)],
    ),
    (
        "117.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("117.3a", RuleSchedule::Update)],
    ),
    (
        "117.5",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("117.5", RuleSchedule::Update)],
    ),
    (
        "119.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("119.4", RuleSchedule::Update)],
    ),
    (
        "302.6",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("302.6", RuleSchedule::Update)],
    ),
    (
        "305.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("305.1", RuleSchedule::Update)],
    ),
    (
        "305.6",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("305.6", RuleSchedule::Update)],
    ),
    (
        "404.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("404.1", RuleSchedule::Update)],
    ),
    (
        "404.3",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("404.3", RuleSchedule::Update)],
    ),
    (
        "500.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("500.1", RuleSchedule::Update)],
    ),
    (
        "500.2",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("500.2", RuleSchedule::Update)],
    ),
    (
        "500.3",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("500.3", RuleSchedule::Update)],
    ),
    (
        "500.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("500.4", RuleSchedule::Update)],
    ),
    (
        "500.5",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("500.5", RuleSchedule::Update)],
    ),
    (
        "502.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("502.1", RuleSchedule::Update)],
    ),
    (
        "502.2",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("502.2", RuleSchedule::Update)],
    ),
    (
        "502.3",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("502.3", RuleSchedule::Update)],
    ),
    (
        "504.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("504.1", RuleSchedule::Update)],
    ),
    (
        "506.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("506.1", RuleSchedule::Update)],
    ),
    (
        "506.2",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("506.2", RuleSchedule::Update)],
    ),
    (
        "506.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("506.4", RuleSchedule::Update)],
    ),
    (
        "506.5",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("506.5", RuleSchedule::Update)],
    ),
    (
        "507.1",
        RuleSchedule::Update,
        RuleCarry::AtStepStart("507.1", Step::BeginningOfCombat),
        &[("507.1", RuleSchedule::Update)],
    ),
    (
        "508.1a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("508.1a", RuleSchedule::Update)],
    ),
    (
        "508.1f",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("508.1f", RuleSchedule::Update)],
    ),
    (
        "508.1g",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("508.1g", RuleSchedule::Update)],
    ),
    (
        "508.1k",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("508.1k", RuleSchedule::Update)],
    ),
    (
        "508.8",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("508.8", RuleSchedule::Update)],
    ),
    (
        "509.1a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("509.1a", RuleSchedule::Update)],
    ),
    (
        "509.1g",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("509.1g", RuleSchedule::Update)],
    ),
    (
        "509.1h",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("509.1h", RuleSchedule::Update)],
    ),
    (
        "509.1i",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("509.1i", RuleSchedule::Update)],
    ),
    (
        "509.3b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("509.3b", RuleSchedule::Update)],
    ),
    (
        "509.3g",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("509.3g", RuleSchedule::Update)],
    ),
    (
        "510.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("510.1", RuleSchedule::Update)],
    ),
    (
        "510.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("510.4", RuleSchedule::Update)],
    ),
    (
        "511.3",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("511.3", RuleSchedule::Update)],
    ),
    (
        "514.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("514.1", RuleSchedule::Update)],
    ),
    (
        "514.2",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("514.2", RuleSchedule::Update)],
    ),
    (
        "514.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("514.3a", RuleSchedule::Update)],
    ),
    (
        "601.2a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("601.2a", RuleSchedule::Update)],
    ),
    (
        "601.2c",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("601.2c", RuleSchedule::Update)],
    ),
    (
        "601.2e",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("601.2e", RuleSchedule::Update)],
    ),
    (
        "601.2f",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("601.2f", RuleSchedule::Update)],
    ),
    (
        "601.2g",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("601.2g", RuleSchedule::Update)],
    ),
    (
        "601.2h",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("601.2h", RuleSchedule::Update)],
    ),
    (
        "601.2i",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("601.2i", RuleSchedule::Update)],
    ),
    (
        "602.2",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("602.2", RuleSchedule::Update)],
    ),
    (
        "603.3",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("603.3", RuleSchedule::Update)],
    ),
    (
        "603.3b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("603.3b", RuleSchedule::Update)],
    ),
    (
        "603.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("603.4", RuleSchedule::Update)],
    ),
    (
        "603.7",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("603.7", RuleSchedule::Update)],
    ),
    (
        "605.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("605.3a", RuleSchedule::Update)],
    ),
    (
        "611.3a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[
            ("611.3a", RuleSchedule::Update),
            ("611.3a/after-turn", RuleSchedule::Update),
            ("611.3a/after-priority-action", RuleSchedule::Update),
            ("611.3a/after-resolution", RuleSchedule::Update),
            ("611.3a/after-state-based", RuleSchedule::Update),
            ("611.3a/after-step-end", RuleSchedule::Update),
            ("611.3a/after-step-started", RuleSchedule::Update),
            ("611.3a/after-cleanup", RuleSchedule::Update),
            ("611.3a/after-turn-end", RuleSchedule::Update),
            ("611.3a", RuleSchedule::SettleEvents),
        ],
    ),
    (
        "613.1b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("613.1b", RuleSchedule::Update)],
    ),
    (
        "701.26b",
        RuleSchedule::Update,
        RuleCarry::Performed("untap"),
        &[("701.26b", RuleSchedule::Update)],
    ),
    (
        "702.171b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("702.171b", RuleSchedule::Update)],
    ),
    (
        "702.22h",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("702.22h", RuleSchedule::Update)],
    ),
    (
        "702.26b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("702.26b", RuleSchedule::Update)],
    ),
    (
        "702.26c",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("702.26c", RuleSchedule::Update)],
    ),
    (
        "714.3b",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("714.3b", RuleSchedule::Update)],
    ),
    (
        "717.4",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("717.4", RuleSchedule::Update)],
    ),
    (
        "730.1",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("730.1", RuleSchedule::Update)],
    ),
    (
        "800.4a",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("800.4a", RuleSchedule::Update)],
    ),
    (
        "903.8",
        RuleSchedule::Update,
        RuleCarry::Generic,
        &[("903.8", RuleSchedule::Update)],
    ),
    (
        "704.5f",
        RuleSchedule::StateBasedActions,
        RuleCarry::StateBased("704.5f/zero-toughness"),
        &[("704.5f", RuleSchedule::StateBasedActions)],
    ),
    (
        "122.3",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("122.3", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5i",
        RuleSchedule::StateBasedActions,
        RuleCarry::StateBased("704.5i/zero-loyalty"),
        &[("704.5i", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5j",
        RuleSchedule::StateBasedActions,
        RuleCarry::StateBased("704.5j/legend-rule"),
        &[("704.5j", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5k",
        RuleSchedule::StateBasedActions,
        RuleCarry::StateBased("704.5k/world-rule"),
        &[("704.5k", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5a",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5a", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.3",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.3", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5b",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5b", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5c",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5c", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5d",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5d", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5e",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5e", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5g",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5g", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5h",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5h", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5m",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5m", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5n",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5n", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5q",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5q", RuleSchedule::StateBasedActions)],
    ),
    (
        "704.5u",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("704.5u", RuleSchedule::StateBasedActions)],
    ),
    (
        "714.4",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("714.4", RuleSchedule::StateBasedActions)],
    ),
    (
        "903.10a",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("903.10a", RuleSchedule::StateBasedActions)],
    ),
    (
        "903.9a",
        RuleSchedule::StateBasedActions,
        RuleCarry::Generic,
        &[("903.9a", RuleSchedule::StateBasedActions)],
    ),
    (
        "702.145d",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.145d", RuleSchedule::SettleEvents)],
    ),
    (
        "702.145g",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.145g", RuleSchedule::SettleEvents)],
    ),
    (
        "702.145c",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.145c", RuleSchedule::SettleEvents)],
    ),
    (
        "702.145f",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.145f", RuleSchedule::SettleEvents)],
    ),
    (
        "702.131b",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.131b", RuleSchedule::SettleEvents)],
    ),
    (
        "701.8a",
        RuleSchedule::SettleEvents,
        RuleCarry::Performed("destroy"),
        &[("701.8a", RuleSchedule::SettleEvents)],
    ),
    (
        "120.6",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("120.6", RuleSchedule::SettleEvents)],
    ),
    (
        "400.6",
        RuleSchedule::SettleEvents,
        RuleCarry::Performed("move-to-zone"),
        &[("400.6", RuleSchedule::SettleEvents)],
    ),
    (
        "729.3",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("729.3", RuleSchedule::SettleEvents)],
    ),
    (
        "122.6",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("122.6", RuleSchedule::SettleEvents)],
    ),
    (
        "702.112b",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.112b", RuleSchedule::SettleEvents)],
    ),
    (
        "701.52a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("701.52a", RuleSchedule::SettleEvents)],
    ),
    (
        "607.2a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("607.2a", RuleSchedule::SettleEvents)],
    ),
    (
        "702.95a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.95a", RuleSchedule::SettleEvents)],
    ),
    (
        "708.2a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("708.2a", RuleSchedule::SettleEvents)],
    ),
    (
        "701.27a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("701.27a", RuleSchedule::SettleEvents)],
    ),
    (
        "701.28a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("701.28a", RuleSchedule::SettleEvents)],
    ),
    (
        "708.8",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("708.8", RuleSchedule::SettleEvents)],
    ),
    (
        "702.179d",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.179d", RuleSchedule::SettleEvents)],
    ),
    (
        "121.4",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("121.4", RuleSchedule::SettleEvents)],
    ),
    (
        "104.2a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("104.2a", RuleSchedule::SettleEvents)],
    ),
    (
        "104.2",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("104.2", RuleSchedule::SettleEvents)],
    ),
    (
        "104.4a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("104.4a", RuleSchedule::SettleEvents)],
    ),
    (
        "104.1",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("104.1", RuleSchedule::SettleEvents)],
    ),
    (
        "400.7a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("400.7a", RuleSchedule::SettleEvents)],
    ),
    (
        "702.151b",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.151b", RuleSchedule::SettleEvents)],
    ),
    (
        "613.1",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[
            ("613.1", RuleSchedule::SettleEvents),
            ("613.1/after-turn", RuleSchedule::Update),
            ("613.1/after-priority-action", RuleSchedule::Update),
            ("613.1/after-resolution", RuleSchedule::Update),
            ("613.1/after-state-based", RuleSchedule::Update),
            ("613.1/after-step-end", RuleSchedule::Update),
            ("613.1/after-step-started", RuleSchedule::Update),
            ("613.1/after-cleanup", RuleSchedule::Update),
            ("613.1/after-turn-end", RuleSchedule::Update),
        ],
    ),
    (
        "400.7j",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("400.7j", RuleSchedule::SettleEvents)],
    ),
    (
        "603.2",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("603.2", RuleSchedule::SettleEvents)],
    ),
    (
        "603.6c",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("603.6c", RuleSchedule::SettleEvents)],
    ),
    (
        "603.6",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("603.6", RuleSchedule::SettleEvents)],
    ),
    (
        "702.140d",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.140d", RuleSchedule::SettleEvents)],
    ),
    (
        "119.9",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("119.9", RuleSchedule::SettleEvents)],
    ),
    (
        "702.94a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.94a", RuleSchedule::SettleEvents)],
    ),
    (
        "702.62a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.62a", RuleSchedule::SettleEvents)],
    ),
    (
        "701.51a",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("701.51a", RuleSchedule::SettleEvents)],
    ),
    (
        "702.95e",
        RuleSchedule::SettleEvents,
        RuleCarry::Generic,
        &[("702.95e", RuleSchedule::SettleEvents)],
    ),
    (
        "603.3d",
        RuleSchedule::TriggerStack,
        RuleCarry::Generic,
        &[("603.3d", RuleSchedule::TriggerStack)],
    ),
];

impl RulePlacement {
    pub fn of(id: &str) -> Option<Self> {
        PLACEMENTS.iter().find(|(known_id, ..)| *known_id == id).map(
            |(known_id, schedule, carry, places)| Self {
                id: known_id,
                schedule: *schedule,
                carry: *carry,
                places,
            },
        )
    }

    pub fn is_performed_event(event: &str) -> bool {
        let matching = PLACEMENTS
            .iter()
            .filter(
                |(_, _, carry, _)| matches!(carry, RuleCarry::Performed(known) if *known == event),
            )
            .count();
        matching > 0
    }

    pub const fn game_and_events(&self) -> Option<(&'static str, &'static str)> {
        match self.carry {
            RuleCarry::GameAndEvents(cause, event) => Some((cause, event)),
            RuleCarry::Performed(_)
            | RuleCarry::StateBased(_)
            | RuleCarry::AtStepStart(_, _)
            | RuleCarry::Generic => None,
        }
    }

    pub const fn performed(&self) -> Option<&'static str> {
        match self.carry {
            RuleCarry::Performed(event) => Some(event),
            RuleCarry::StateBased(_)
            | RuleCarry::AtStepStart(_, _)
            | RuleCarry::GameAndEvents(_, _)
            | RuleCarry::Generic => None,
        }
    }

    pub fn game_only_cause(&self) -> Option<&'static str> {
        match self.carry {
            RuleCarry::StateBased(cause) | RuleCarry::AtStepStart(cause, _) => Some(cause),
            RuleCarry::Generic
                if self.schedule == RuleSchedule::StateBasedActions
                    && !NOT_ONLY_A_GAME_CHECK.contains(&self.id) =>
            {
                Some(self.id)
            }
            RuleCarry::Performed(_) | RuleCarry::GameAndEvents(_, _) | RuleCarry::Generic => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::plugins::{RuleCarry, RulePlacement, RuleSchedule};

    use super::NOT_ONLY_A_GAME_CHECK;

    #[test]
    fn test_usage() {
        let mill = RulePlacement::of("701.17a").unwrap();
        assert_eq!(mill.schedule, RuleSchedule::Update);
        assert_eq!(mill.carry, RuleCarry::Performed("mill"));
        assert_eq!(mill.performed(), Some("mill"));
        let legend = RulePlacement::of("704.5j").unwrap();
        assert_eq!(legend.schedule, RuleSchedule::StateBasedActions);
        assert_eq!(legend.carry, RuleCarry::StateBased("704.5j/legend-rule"));
        assert_eq!(legend.performed(), None);
        let settle = RulePlacement::of("400.6").unwrap();
        assert_eq!(settle.schedule, RuleSchedule::SettleEvents);
        assert_eq!(settle.carry, RuleCarry::Performed("move-to-zone"));
        let lethal_damage = RulePlacement::of("704.5g").unwrap();
        assert_eq!(lethal_damage.schedule, RuleSchedule::StateBasedActions);
        assert_eq!(lethal_damage.carry, RuleCarry::Generic);
        assert_eq!(
            lethal_damage.game_only_cause(),
            Some("704.5g"),
            "a rule placed in the state-based schedule runs from WASM at the check"
        );
        assert_eq!(
            RulePlacement::of("704.5a").unwrap().game_only_cause(),
            Some("704.5a")
        );
        assert_eq!(
            RulePlacement::of("704.5k").unwrap().game_only_cause(),
            Some("704.5k/world-rule")
        );
        for refused in NOT_ONLY_A_GAME_CHECK {
            assert_eq!(
                RulePlacement::of(refused).unwrap().game_only_cause(),
                None,
                "{refused} is not one check of the game"
            );
        }
        assert_eq!(RulePlacement::of("119.5").unwrap().game_only_cause(), None);
        let defending = RulePlacement::of("507.1").unwrap();
        assert_eq!(defending.game_only_cause(), Some("507.1"));
        assert_eq!(
            defending.carry,
            RuleCarry::AtStepStart("507.1", magic_vocabulary::logic::Step::BeginningOfCombat)
        );
        assert_eq!(
            RulePlacement::of("500.1").map(|placement| placement.schedule),
            Some(RuleSchedule::Update)
        );
        let layers = RulePlacement::of("613.1").unwrap();
        assert_eq!(layers.places.len(), 9, "settle plus the eight layers runs");
        assert_eq!(RulePlacement::of("611.3a").unwrap().places.len(), 10);
        assert_eq!(
            RulePlacement::of("603.3d").map(|placement| placement.schedule),
            Some(RuleSchedule::TriggerStack)
        );
        assert!(RulePlacement::of("999.9").is_none());
    }
}
