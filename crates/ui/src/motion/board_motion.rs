use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::layout;
use crate::{
    BoardSnapshot, CardSnapshot, FlightMotion, LifeMotion, MotionLayer, PileMember, PlacedCard,
    SlideMember, SlideMotion, TapMotion,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoardMotion {
    pub generation: u64,
    pub flights: Vec<FlightMotion>,
    pub taps: Vec<TapMotion>,
    pub slides: Vec<SlideMotion>,
    pub life: Vec<LifeMotion>,
}

impl BoardMotion {
    #[must_use]
    pub fn from_snapshots(
        old: &BoardSnapshot,
        new: &BoardSnapshot,
        layout: &layout::BoardLayout,
    ) -> Self {
        let places = Self::placements(old, layout);
        Self::from_places(&places, old, new, layout)
    }
}

#[atomic_delegates]
impl BoardMotion {
    #[must_use]
    pub fn from_places(
        old_places: &[PlacedCard],
        old: &BoardSnapshot,
        new: &BoardSnapshot,
        layout: &layout::BoardLayout,
    ) -> Self {
    }
}

#[atomic_delegates]
impl BoardMotion {
    #[must_use]
    pub fn retarget(
        &self,
        old_places: &[PlacedCard],
        old: &BoardSnapshot,
        new: &BoardSnapshot,
        layout: &layout::BoardLayout,
        elapsed_ms: u32,
    ) -> Self {
    }

    #[must_use]
    pub fn continued(
        &self,
        fresh: BoardMotion,
        new: &BoardSnapshot,
        layout: &layout::BoardLayout,
        elapsed_ms: u32,
    ) -> Self {
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {}

    pub fn carry_over(
        &self,
        result: &mut BoardMotion,
        new: &BoardSnapshot,
        layout: &layout::BoardLayout,
    ) {
    }

    #[must_use]
    pub fn total_ms(&self) -> u32 {}

    #[must_use]
    pub fn hidden_entities(&self) -> Vec<Entity> {}

    #[must_use]
    pub fn hidden_for(&self, seat: usize) -> Vec<Entity> {}

    #[must_use]
    pub fn flight_angle_at(flight: &FlightMotion, elapsed_ms: u32) -> f32 {}

    #[must_use]
    pub fn flight_rect_at(flight: &FlightMotion, elapsed_ms: u32) -> layout::Rect {}

    #[must_use]
    pub fn flight_opacities(flight: &FlightMotion, elapsed_ms: u32) -> (f32, f32) {}

    #[must_use]
    pub fn tap_opacities(tap: &TapMotion, elapsed_ms: u32) -> (f32, f32) {}

    #[must_use]
    pub fn layer_order(&self) -> Vec<MotionLayer> {}

    #[must_use]
    pub fn slide_rect_at(slide: &SlideMotion, elapsed_ms: u32) -> layout::Rect {}

    #[must_use]
    pub fn tap_rect_at(tap: &TapMotion, elapsed_ms: u32) -> layout::Rect {}

    #[must_use]
    pub fn angle_at(tap: &TapMotion, elapsed_ms: u32) -> f32 {}

    #[must_use]
    pub fn grey_at(tap: &TapMotion, elapsed_ms: u32) -> f32 {}

    #[must_use]
    pub fn life_at(motion: &LifeMotion, elapsed_ms: u32) -> i32 {}

    #[must_use]
    pub fn pulse_strength(elapsed_ms: u32) -> f32 {}

    #[must_use]
    pub fn local_t(elapsed_ms: u32, delay_ms: u32, duration_ms: u32) -> f32 {}

    #[must_use]
    pub fn lerp_rect(from: layout::Rect, to: layout::Rect, t: f32) -> layout::Rect {}

    #[must_use]
    pub fn ease_out(t: f32) -> f32 {}

    #[must_use]
    pub fn ease_in_out(t: f32) -> f32 {}

    #[must_use]
    pub fn placements(board: &BoardSnapshot, layout: &layout::BoardLayout) -> Vec<PlacedCard> {}
}

#[rustfmt::skip]
impl BoardMotion {
    #[must_use] pub fn life_for(&self, player: Entity) -> Option<LifeMotion> { self.life.iter().find(|motion| motion.player == player).copied() }
}

#[atomic_delegates]
impl BoardMotion {
    #[must_use]
    pub(crate) fn covered_origins(flights: &[FlightMotion], taps: &[TapMotion]) -> Vec<Entity> {}

    #[must_use]
    pub(crate) fn pile_badge_count(before: usize, after: usize, landed: bool) -> usize {}

    #[must_use]
    pub(crate) fn pile_members(
        new_places: &[PlacedCard],
        old_places: &[PlacedCard],
        subject: &PlacedCard,
    ) -> Vec<PileMember> {
    }

    #[must_use]
    pub(crate) fn pile_top_count(board: &BoardSnapshot, place: &PlacedCard) -> usize {}

    #[must_use]
    pub(crate) fn flight_for(
        old_place: &PlacedCard,
        place: &PlacedCard,
        old: &BoardSnapshot,
        new: &BoardSnapshot,
        new_places: &[PlacedCard],
        old_places: &[PlacedCard],
    ) -> FlightMotion {
    }

    #[must_use]
    pub(crate) fn single_slide(old: &PlacedCard, new: &PlacedCard) -> SlideMotion {}

    #[must_use]
    pub(crate) fn grouped_slide(group: &[(PlacedCard, PlacedCard)]) -> Option<SlideMotion> {}

    #[must_use]
    pub(crate) fn grouped_slides(slide_places: Vec<(PlacedCard, PlacedCard)>) -> Vec<SlideMotion> {}

    #[must_use]
    pub(crate) fn slid_members(
        state: &BoardMotion,
        slide: &SlideMotion,
        elapsed_ms: u32,
    ) -> Vec<SlideMember> {
    }

    #[must_use]
    pub(crate) fn field_places(
        board: &BoardSnapshot,
        layout: &layout::BoardLayout,
    ) -> Vec<PlacedCard> {
    }

    #[must_use]
    pub(crate) fn slot_rects(
        layout: &layout::BoardLayout,
        top: &CardSnapshot,
        count: usize,
        card_width: f32,
        card_height: f32,
        cursor: f32,
        centre_y: f32,
    ) -> (Vec<layout::Rect>, f32) {
    }

    #[must_use]
    pub(crate) fn rects_moved(a: layout::Rect, b: layout::Rect) -> bool {}
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::layout;
    use crate::{BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_snapshots(&view.snapshot, &view.snapshot, &layout);
        assert_eq!(motion.flights.len(), 0);
        assert_eq!(motion.total_ms(), 0);
        assert_eq!(BoardMotion::default().generation, 0);
        assert_eq!(motion.life_for(view.snapshot.players[0].id), None);
    }
}
