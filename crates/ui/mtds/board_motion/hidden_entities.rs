use bevy::prelude::Entity;

use crate::BoardMotion;

#[must_use]
pub fn hidden_entities(state: &BoardMotion) -> Vec<Entity> {
    let mut hidden: Vec<Entity> =
        state.flights.iter().map(|flight| flight.to_card.entity).collect();
    hidden.extend(state.taps.iter().map(|tap| tap.to_card.entity));
    for slide in &state.slides {
        hidden.push(slide.card.entity);
        hidden.extend(slide.members.iter().map(|member| member.card.entity));
    }
    hidden
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        assert_eq!(
            BoardMotion::hidden_entities(&BoardMotion::default()).len(),
            0
        );
    }
}
