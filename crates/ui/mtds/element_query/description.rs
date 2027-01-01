#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn description(element_query: &testing::browser_battle::ElementQuery) -> String {
    let mut parts = vec![format!("seat {}", element_query.seat)];
    if let Some(place) = &element_query.place {
        parts.push(format!("place={place}"));
    }
    if let Some(name) = &element_query.name {
        parts.push(format!("name={name:?}"));
    }
    if let Some(card) = element_query.card {
        parts.push(format!("data-card={card}"));
    }
    if let Some(owner) = &element_query.owner {
        parts.push(format!("owner={owner}"));
    }
    if element_query.is_untapped == Some(false) {
        parts.push("untapped".to_owned());
    }
    if element_query.is_untapped == Some(true) {
        parts.push("tapped".to_owned());
    }
    if element_query.is_attacking == Some(true) {
        parts.push("attacking".to_owned());
    }
    parts.push(format!("occurrence={}", element_query.occurrence));
    parts.join(" ")
}

// no test_usage necessary
