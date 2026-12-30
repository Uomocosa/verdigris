use std::fmt::Write as _;

use crate::battlefield;
use crate::{CardFace, Counter};

pub fn counters_svg(face: &CardFace) -> String {
    let mut kinds: Vec<Counter> = Vec::new();
    for counter in &face.counters {
        if counter.amount <= 0 {
            continue;
        }
        let key = if counter.label == "-1/-1" || counter.label == "\u{2212}1/\u{2212}1" {
            "-1/-1"
        } else {
            counter.label.as_str()
        };
        if let Some(found) = kinds.iter_mut().find(|existing| existing.label == key) {
            found.amount = found.amount.saturating_add(counter.amount);
        } else {
            kinds.push(Counter {
                label: key.to_owned(),
                amount: counter.amount,
            });
        }
    }
    if kinds.is_empty() {
        return String::new();
    }
    let shown = kinds.len().min(battlefield::constants::COUNTER_MAX_KINDS);
    let has_more = kinds.len() > shown;
    let total = shown.saturating_add(usize::from(has_more));
    let step = if total > battlefield::constants::COUNTER_MAX_KINDS {
        23.0
    } else {
        battlefield::constants::COUNTER_SIZE + battlefield::constants::BADGE_GAP
    };
    let cx = battlefield::constants::COUNTER_SIZE.mul_add(
        -0.5,
        battlefield::constants::CARD_WIDTH - battlefield::constants::COUNTER_RIGHT_INSET,
    );
    let mut shadows = String::new();
    let mut badges = String::new();
    for index in 0..total {
        let cy = f32::mul_add(
            f32::from(u16::try_from(index).unwrap_or(u16::MAX)),
            step,
            battlefield::constants::COUNTER_SIZE.mul_add(0.5, battlefield::constants::COUNTER_TOP),
        );
        let _ = write!(
            shadows,
            "<circle cx=\"{cx}\" cy=\"{}\" r=\"{}\" fill=\"#000000\" opacity=\"0.67\"/>",
            cy + 1.0,
            battlefield::constants::COUNTER_SIZE * 0.5
        );
        let text = if index >= shown {
            "\u{2026}".to_owned()
        } else if let Some(counter) = kinds.get(index) {
            if counter.label == "+1/+1" {
                format!("+{}", counter.amount)
            } else if counter.label == "-1/-1" {
                format!("\u{2212}{}", counter.amount)
            } else {
                format!("{}", counter.amount)
            }
        } else {
            String::new()
        };
        let text_size = if text.chars().count() > 3 {
            battlefield::constants::COUNTER_TEXT_SIZE_SMALL
        } else {
            battlefield::constants::COUNTER_TEXT_SIZE
        };
        let escaped = CardFace::escape_text(&text);
        let _ = write!(
            badges,
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"url(#counter-grad)\" stroke=\"{}\" stroke-width=\"1.5\"/><text x=\"{cx}\" y=\"{cy}\" font-family=\"Inter\" font-size=\"{text_size}\" font-weight=\"800\" font-variation-settings=\"'wght' 800\" fill=\"#ffffff\" text-anchor=\"middle\" dominant-baseline=\"central\">{escaped}</text>",
            battlefield::constants::COUNTER_SIZE * 0.5,
            battlefield::constants::COUNTER_BORDER
        );
    }
    format!(
        "<defs><filter id=\"counter-shadow\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"1.5\"/></filter></defs><g filter=\"url(#counter-shadow)\">{shadows}</g>{badges}"
    )
}

// no test_usage necessary
