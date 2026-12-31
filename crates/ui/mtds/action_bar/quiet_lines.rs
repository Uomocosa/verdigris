use crate::views::{self, ActionBar};

pub fn quiet_lines(label: &str, box_width: f32, scale: f32) -> Vec<String> {
    let size = ActionBar::quiet_text_size(label, box_width, scale);
    let padding = if scale < 1.0 { 12.0 } else { 16.0 * scale };
    let usable = (box_width - padding).max(views::CHAR_WIDTH_EM * size);
    let measure = |text: &str| {
        views::CHAR_WIDTH_EM
            * f32::from(u16::try_from(text.chars().count()).unwrap_or(u16::MAX))
            * size
    };
    if scale >= 1.0 && measure(label) <= usable {
        return vec![label.to_owned()];
    }
    let words: Vec<&str> = label.split(' ').collect();
    let mut best: Option<(f32, usize)> = None;
    for split in 1..words.len() {
        let first = words.iter().take(split).copied().collect::<Vec<_>>().join(" ");
        let second = words.iter().skip(split).copied().collect::<Vec<_>>().join(" ");
        let widest = measure(&first).max(measure(&second));
        if best.is_none_or(|(best_width, _)| widest < best_width) {
            best = Some((widest, split));
        }
    }
    if let Some((widest, split)) = best
        && widest <= usable
    {
        return vec![
            words.iter().take(split).copied().collect::<Vec<_>>().join(" "),
            words.iter().skip(split).copied().collect::<Vec<_>>().join(" "),
        ];
    }
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in label.split(' ') {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if measure(&candidate) <= usable || current.is_empty() {
            candidate.clone_into(&mut current);
        } else {
            lines.push(std::mem::take(&mut current));
            word.clone_into(&mut current);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(label.to_owned());
    }
    lines
}

// no test_usage necessary
