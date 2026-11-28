use bevy::prelude::Component;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blocked;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attacking;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Creature;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnBattlefield;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SummoningSick;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tapped;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HadFirstStrikeAsDamageBegan;
