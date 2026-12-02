use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// 208.1.
///
/// A creature card has two numbers separated by a slash printed in its lower right corner. The
/// first number is its power (the amount of damage it deals in combat); the second is its toughness
/// (the amount of damage needed to destroy it). For example, 2/3 means the object has power 2 and
/// toughness 3. Power and toughness can be modified or set to particular values by effects.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct EffectivePT(pub terms::PowerToughness);
