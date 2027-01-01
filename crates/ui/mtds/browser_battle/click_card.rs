#[cfg(test)]
use bevy::prelude::Entity;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn click_card(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    seat: usize,
    entity: Entity,
    places: &[&str],
) -> Result<(), verdigris_rule_engine::testing::PlayError> {
    let bits = entity.to_bits();
    for place in places {
        let by_id = testing::browser_battle::ElementQuery::new(seat).place(place).card_id(bits);
        if let Some(found) = browser_battle.find_optional(&by_id, 2) {
            return browser_battle.click_at(found.seat, found.x, found.y, &found.label, true);
        }
    }
    let any_id = testing::browser_battle::ElementQuery::new(seat).card_id(bits);
    if let Some(found) = browser_battle.find_optional(&any_id, 2) {
        return browser_battle.click_at(found.seat, found.x, found.y, &found.label, true);
    }
    let name = browser_battle.card_name(entity);
    let occurrence = browser_battle.same_name_occurrence(entity);
    for place in places {
        let by_name = testing::browser_battle::ElementQuery::new(seat)
            .place(place)
            .named(&name)
            .occurrence(occurrence);
        if let Some(found) = browser_battle.find_optional(&by_name, 3) {
            return browser_battle.click_at(found.seat, found.x, found.y, &found.label, true);
        }
    }
    let by_name_any =
        testing::browser_battle::ElementQuery::new(seat).named(&name).occurrence(occurrence);
    match browser_battle.find_optional(&by_name_any, 3) {
        Some(found) => browser_battle.click_at(found.seat, found.x, found.y, &found.label, true),
        None => Err(testing::browser_battle::BrowserBattle::failed(format!(
            "no element for {} (data-card={bits}) on seat {seat}; {}",
            name,
            browser_battle.elements_summary(seat)
        ))),
    }
}

// no test_usage necessary
