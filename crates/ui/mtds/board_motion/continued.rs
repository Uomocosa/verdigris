use crate::BoardMotion;
use crate::BoardSnapshot;
use crate::layout;

pub fn continued(
    state: &BoardMotion,
    fresh: BoardMotion,
    new: &BoardSnapshot,
    layout: &layout::BoardLayout,
    elapsed_ms: u32,
) -> BoardMotion {
    let mut flights = fresh.flights;
    let mut taps = fresh.taps;
    let mut slides = fresh.slides;
    let mut life = fresh.life;
    for flight in &mut flights {
        flight.delay_ms = flight.delay_ms.saturating_add(elapsed_ms);
        if let Some(current) = state
            .flights
            .iter()
            .find(|old_flight| old_flight.to_card.origin_entity == flight.to_card.origin_entity)
        {
            flight.from_rect = BoardMotion::flight_rect_at(current, elapsed_ms);
            flight.from_card = current.to_card.clone();
            flight.from_zone = current.to_zone;
            flight.from_seat = current.to_seat;
        } else if let Some(current) = state
            .slides
            .iter()
            .find(|old_slide| old_slide.card.origin_entity == flight.to_card.origin_entity)
        {
            flight.from_rect = BoardMotion::slide_rect_at(current, elapsed_ms);
        } else if let Some(current) = state
            .taps
            .iter()
            .find(|old_tap| old_tap.to_card.origin_entity == flight.to_card.origin_entity)
        {
            flight.from_rect = BoardMotion::tap_rect_at(current, elapsed_ms);
        }
    }
    for tap in &mut taps {
        tap.delay_ms = tap.delay_ms.saturating_add(elapsed_ms);
        if let Some(current) = state
            .taps
            .iter()
            .find(|old_tap| old_tap.to_card.origin_entity == tap.to_card.origin_entity)
        {
            tap.from_rect = BoardMotion::tap_rect_at(current, elapsed_ms);
            tap.angle_from = BoardMotion::angle_at(current, elapsed_ms);
            tap.grey_from = BoardMotion::grey_at(current, elapsed_ms);
        } else if let Some(current) = state
            .flights
            .iter()
            .find(|old_flight| old_flight.to_card.origin_entity == tap.to_card.origin_entity)
        {
            tap.from_rect = BoardMotion::flight_rect_at(current, elapsed_ms);
        } else if let Some(current) = state
            .slides
            .iter()
            .find(|old_slide| old_slide.card.origin_entity == tap.to_card.origin_entity)
        {
            tap.from_rect = BoardMotion::slide_rect_at(current, elapsed_ms);
        }
    }
    for slide in &mut slides {
        slide.delay_ms = slide.delay_ms.saturating_add(elapsed_ms);
        if let Some(current) = state
            .flights
            .iter()
            .find(|old_flight| old_flight.to_card.origin_entity == slide.card.origin_entity)
        {
            slide.from_rect = BoardMotion::flight_rect_at(current, elapsed_ms);
        } else if let Some(current) = state
            .slides
            .iter()
            .find(|old_slide| old_slide.card.origin_entity == slide.card.origin_entity)
        {
            slide.from_rect = BoardMotion::slide_rect_at(current, elapsed_ms);
        } else if let Some(current) = state
            .taps
            .iter()
            .find(|old_tap| old_tap.to_card.origin_entity == slide.card.origin_entity)
        {
            slide.from_rect = BoardMotion::tap_rect_at(current, elapsed_ms);
        }
        slide.members = BoardMotion::slid_members(state, slide, elapsed_ms);
    }
    for motion in &mut life {
        motion.delay_ms = motion.delay_ms.saturating_add(elapsed_ms);
        if let Some(current) =
            state.life.iter().find(|old_motion| old_motion.player == motion.player)
        {
            motion.from = BoardMotion::life_at(current, elapsed_ms);
        }
    }
    let mut result = BoardMotion {
        generation: state.generation.saturating_add(1),
        flights,
        taps,
        slides,
        life,
    };
    state.carry_over(&mut result, new, layout);
    result
}

// no test_usage necessary
