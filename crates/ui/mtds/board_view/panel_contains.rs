use crate::views;
use views::Clickable;

pub fn panel_contains(group: &[&Clickable], line: &Clickable) -> bool {
    let Some(first) = group.first() else {
        return false;
    };
    let Some(last) = group.last() else {
        return false;
    };
    (line.rect.x - first.rect.x).abs() < 0.01
        && (line.rect.y - (last.rect.y + last.rect.height)).abs() < 1.0
}

// no test_usage necessary
