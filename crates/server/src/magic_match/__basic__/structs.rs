use verdigris_rule_engine::actions;

use crate::MoveKind;
use crate::magic_match;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferedMove {
    pub number: u32,
    pub seat: u32,
    pub prepared: magic_match::PreparedMove,
    pub kind: MoveKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceOffer {
    pub prepared: magic_match::PreparedMove,
    pub text: String,
    pub card: Option<u64>,
    pub kind: MoveKind,
    pub target_player: Option<u32>,
    pub target_stack: Option<u64>,
    pub damage_source: Option<u64>,
    pub damage_receiver_card: Option<u64>,
    pub damage_receiver_player: Option<u32>,
    pub damage_total: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManaOffer {
    pub action: actions::Action,
    pub text: String,
    pub card: u64,
}
