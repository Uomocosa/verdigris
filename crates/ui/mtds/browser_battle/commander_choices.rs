#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn commander_choices(
    seat: usize,
    state: &serde_json::Value,
    elements: &[testing::browser_battle::PageElement],
) -> Vec<(testing::browser_battle::PageElement, String)> {
    let who = testing::browser_battle::BrowserBattle::player_label(seat);
    let button = |label: &str| {
        elements.iter().find(|item| item.place == "button" && item.name == label).cloned()
    };
    let mut choices: Vec<(testing::browser_battle::PageElement, String)> = Vec::new();
    let mut add = |item: Option<testing::browser_battle::PageElement>, text: String| {
        choices.extend(item.map(|found| (found, text)));
    };
    add(button("Done"), format!("{who} confirms"));
    add(button("Block"), format!("{who} blocks"));
    add(button("Attack"), format!("{who} attacks"));
    for item in elements.iter().filter(|item| item.place == "list") {
        add(Some(item.clone()), format!("{who} chooses: {}", item.name));
    }
    for item in elements.iter().filter(|item| {
        item.can_act && (item.place == "portrait" || item.owner.as_deref() == Some("opponent"))
    }) {
        add(Some(item.clone()), format!("{who} chooses {}", item.name));
    }
    add(button("Attack with all"), format!("{who} attacks"));
    add(button("No attack"), format!("{who} doesn't attack"));
    add(button("No block"), format!("{who} doesn't block"));
    let is_own_main = state["active"] == state["your"]
        && matches!(
            state["step"].as_str(),
            Some("PrecombatMain" | "PostcombatMain")
        );
    let costs = testing::browser_battle::BrowserBattle::commander_costs();
    let mut playable: Vec<(bool, i32, testing::browser_battle::PageElement)> = elements
        .iter()
        .filter(|item| item.can_act && (item.place == "hand" || item.place == "command"))
        .filter_map(|item| costs.get(&item.name).map(|(cost, land)| (*land, *cost, item.clone())))
        .collect();
    playable.sort_by_key(|(land, cost, _)| (!*land, std::cmp::Reverse(*cost)));
    for (land, _, item) in playable.into_iter().filter(|_| is_own_main) {
        let verb = if land { "plays" } else { "casts" };
        let text = format!("{who} {verb} {}", item.name);
        add(Some(item), text);
    }
    add(button("Pass"), format!("{who} passes"));
    for item in elements.iter().filter(|item| item.can_act && item.card.is_some()) {
        add(Some(item.clone()), format!("{who} chooses {}", item.name));
    }
    choices
}

// no test_usage necessary
