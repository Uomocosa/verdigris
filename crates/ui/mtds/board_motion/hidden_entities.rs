use crate::BoardMotion;

#[must_use]
pub fn hidden_entities(state: &BoardMotion) -> Vec<u64> {
    let mut hidden: Vec<u64> = state.flights.iter().map(|flight| flight.to_card.id).collect();
    hidden.extend(state.taps.iter().map(|tap| tap.to_card.id));
    for slide in &state.slides {
        hidden.push(slide.card.id);
        hidden.extend(slide.members.iter().map(|member| member.card.id));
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
