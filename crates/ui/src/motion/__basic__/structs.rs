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
    pub angle_degrees: f32,
    pub slot_id: u64,
    pub slot_index: usize,
    pub slot_count: usize,
    pub pile_count: usize,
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
    pub from_angle_degrees: f32,
    pub to_angle_degrees: f32,
    pub from_pile_count: usize,
    pub to_pile_count: usize,
    pub to_members: Vec<PileMember>,
    pub to_slot_index: usize,
    pub to_slot_count: usize,
    pub delay_ms: u32,
    pub duration_ms: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PileMember {
    pub card: CardSnapshot,
    pub from_rect: layout::Rect,
    pub to_rect: layout::Rect,
    pub angle_degrees: f32,
    pub slot_index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlideMember {
    pub card: CardSnapshot,
    pub from_rect: layout::Rect,
    pub to_rect: layout::Rect,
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
    pub to_members: Vec<PileMember>,
    pub to_slot_index: usize,
    pub to_slot_count: usize,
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
    pub angle_degrees: f32,
    pub pile_count: usize,
    pub members: Vec<SlideMember>,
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

#[derive(Clone, Debug, Default)]
pub struct MotionClock {
    pub virtual_us: Option<u64>,
    pub real_origin: Option<std::time::Instant>,
    pub motion_start_us: Option<u64>,
    pub motion_pending: bool,
    pub pulse_player: Option<Entity>,
    pub pulse_start_us: u64,
    pub pulse_timer_running: bool,
}
