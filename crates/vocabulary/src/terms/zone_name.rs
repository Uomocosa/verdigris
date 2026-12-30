use crate::terms;
use bevy::prelude::Component;

/// 400.1.
///
/// A zone is a place where objects can be during a game. There are normally seven zones: library,
/// hand, battlefield, graveyard, stack, exile, and command. Some older cards also use the ante
/// zone. Each player has their own library, hand, and graveyard. The other zones are shared by all
/// players.
///
/// # Notes
///
/// `ZoneName` names the kind of zone, not a specific player's zone; `terms::Zone` pairs it with
/// the player or controller named by card text.
#[derive(
    Component,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum ZoneName {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
    Command,
}

#[rustfmt::skip]
impl From<terms::OwnedZoneName> for ZoneName { fn from(zone: terms::OwnedZoneName) -> Self { *zone } }

#[rustfmt::skip]
impl PartialEq<terms::OwnedZoneName> for ZoneName { fn eq(&self, other: &terms::OwnedZoneName) -> bool { *self == **other } }

#[rustfmt::skip]
impl PartialEq<ZoneName> for terms::OwnedZoneName { fn eq(&self, other: &ZoneName) -> bool { **self == *other } }

#[rustfmt::skip]
impl From<terms::BattlefieldName> for ZoneName { fn from(zone: terms::BattlefieldName) -> Self { *zone } }

#[rustfmt::skip]
impl PartialEq<terms::BattlefieldName> for ZoneName { fn eq(&self, other: &terms::BattlefieldName) -> bool { *self == **other } }

#[rustfmt::skip]
impl PartialEq<ZoneName> for terms::BattlefieldName { fn eq(&self, other: &ZoneName) -> bool { **self == *other } }

#[rustfmt::skip]
impl From<terms::LibraryName> for ZoneName { fn from(zone: terms::LibraryName) -> Self { *zone } }

#[rustfmt::skip]
impl PartialEq<terms::LibraryName> for ZoneName { fn eq(&self, other: &terms::LibraryName) -> bool { *self == **other } }

#[rustfmt::skip]
impl PartialEq<ZoneName> for terms::LibraryName { fn eq(&self, other: &ZoneName) -> bool { **self == *other } }

// no test_usage necessary
