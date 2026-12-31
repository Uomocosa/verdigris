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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManaOffer {
    pub action: actions::Action,
    pub text: String,
    pub card: u64,
}
