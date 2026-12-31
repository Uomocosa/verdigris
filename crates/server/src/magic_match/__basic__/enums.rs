use bevy::prelude::Entity;
use verdigris_rule_engine::actions;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreparedMove {
    Action(actions::Action),
    Attacker(Entity),
    Blocker(actions::BlockAssignment),
    Damage { source: Entity, target: Entity },
    Pick(Entity),
    Mode(usize),
    Number(u32),
}
