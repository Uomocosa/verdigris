#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn finder_script(element_query: &testing::browser_battle::ElementQuery) -> String {
    let mut checks: Vec<String> = Vec::new();
    if let Some(place) = &element_query.place {
        checks.push(format!(
            "e.dataset.place === {}",
            testing::browser_battle::ElementQuery::escape_js(place)
        ));
    }
    if let Some(name) = &element_query.name {
        checks.push(format!(
            "e.getAttribute('aria-label') === {}",
            testing::browser_battle::ElementQuery::escape_js(name)
        ));
    }
    if let Some(card) = element_query.card {
        checks.push(format!(
            "e.dataset.card === {}",
            testing::browser_battle::ElementQuery::escape_js(&card.to_string())
        ));
    }
    if let Some(owner) = &element_query.owner {
        checks.push(format!(
            "e.dataset.owner === {}",
            testing::browser_battle::ElementQuery::escape_js(owner)
        ));
    }
    if let Some(untapped) = element_query.is_untapped {
        checks.push(format!("e.dataset.tapped === '{untapped}'"));
    }
    if let Some(attacking) = element_query.is_attacking {
        checks.push(format!("e.dataset.attacking === '{attacking}'"));
    }
    let filter = if checks.is_empty() {
        "true".to_owned()
    } else {
        checks.join(" && ")
    };
    format!(
        "(() => {{ const els = [...document.querySelectorAll('#elements button, #elements div.zone')]; \
         const found = els.filter(e => {filter}).filter(e => {{ const r = e.getBoundingClientRect(); return r.width >= 10 && r.height >= 10; }}); const hit = found[{occ}]; \
         if (!hit) return null; const r = hit.getBoundingClientRect(); \
         return {{ x: r.x + r.width / 2, y: r.y + r.height / 2, w: r.width, h: r.height }}; }})()",
        occ = element_query.occurrence
    )
}

// no test_usage necessary
