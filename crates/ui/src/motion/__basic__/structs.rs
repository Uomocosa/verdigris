use bevy::prelude::Entity;

use crate::CardSnapshot;
use crate::ZoneKind;
use crate::layout;

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedCard {
    pub card: CardSnapshot,
    pub seat: usize,
    pub zone: ZoneKind,
    pub rect: layout::Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlightMotion {
    pub from_card: CardSnapshot,
    pub to_card: CardSnapshot,
    pub from_zone: ZoneKind,
    pub from_seat: usize,
    pub to_zone: ZoneKind,
    pub to_seat: usize,
    pub from_rect: layout::Rect,
    pub to_rect: layout::Rect,
    pub delay_ms: u32,
    pub duration_ms: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TapMotion {
    pub from_card: CardSnapshot,
    pub to_card: CardSnapshot,
    pub seat: usize,
    pub from_rect: layout::Rect,
    pub to_rect: layout::Rect,
    pub angle_from: f32,
    pub angle_to: f32,
    pub grey_from: f32,
    pub grey_to: f32,
    pub delay_ms: u32,
    pub duration_ms: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlideMotion {
    pub card: CardSnapshot,
    pub zone: ZoneKind,
    pub seat: usize,
    pub from_rect: layout::Rect,
    pub to_rect: layout::Rect,
    pub delay_ms: u32,
    pub duration_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifeMotion {
    pub player: Entity,
    pub from: i32,
    pub to: i32,
    pub delay_ms: u32,
}
