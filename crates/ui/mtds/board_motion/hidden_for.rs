use bevy::prelude::Entity;

use crate::BoardMotion;

#[must_use]
pub fn hidden_for(state: &BoardMotion, seat: usize) -> Vec<Entity> {
    let mut hidden: Vec<Entity> = state
        .flights
        .iter()
        .filter(|flight| flight.to_seat == seat)
        .map(|flight| flight.to_card.entity)
        .collect();
    for flight in state.flights.iter().filter(|flight| flight.to_seat == seat) {
        hidden.extend(flight.to_members.iter().map(|member| member.card.entity));
    }
    hidden.extend(state.taps.iter().filter(|tap| tap.seat == seat).map(|tap| tap.to_card.entity));
    for tap in state.taps.iter().filter(|tap| tap.seat == seat) {
        hidden.extend(tap.to_members.iter().map(|member| member.card.entity));
    }
    for slide in state.slides.iter().filter(|slide| slide.seat == seat) {
        hidden.push(slide.card.entity);
        hidden.extend(slide.members.iter().map(|member| member.card.entity));
    }
    hidden.dedup();
    hidden
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        assert_eq!(BoardMotion::hidden_for(&BoardMotion::default(), 0).len(), 0);
        assert_eq!(BoardMotion::hidden_for(&BoardMotion::default(), 1).len(), 0);
    }
}
