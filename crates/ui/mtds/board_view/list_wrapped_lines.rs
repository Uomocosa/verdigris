use crate::BoardLayout;
use crate::views;

pub fn list_wrapped_lines(layout: &BoardLayout, text: &str, width: f32) -> usize {
    let scale = layout.scale;
    let per_char = views::CHAR_WIDTH_EM * views::LIST_TEXT_SIZE * scale;
    let usable = views::LIST_SIDE_PADDING.mul_add(-scale, width).max(per_char);
    let measure =
        |word: &str| per_char * f32::from(u16::try_from(word.chars().count()).unwrap_or(u16::MAX));
    let mut lines = 1_usize;
    let mut current = String::new();
    for word in text.split(' ') {
        if measure(word) > usable {
            if !current.is_empty() {
                lines = lines.saturating_add(1);
                current.clear();
            }
            let mut line_width = 0.0_f32;
            for _ in word.chars() {
                line_width += per_char;
                if line_width > usable {
                    lines = lines.saturating_add(1);
                    line_width = per_char;
                }
            }
            word.clone_into(&mut current);
            continue;
        }
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if measure(&candidate) <= usable || current.is_empty() {
            candidate.clone_into(&mut current);
        } else {
            lines = lines.saturating_add(1);
            word.clone_into(&mut current);
        }
    }
    lines
}

// no test_usage necessary
