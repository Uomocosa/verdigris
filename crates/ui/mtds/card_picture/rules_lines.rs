use mirrorworks::{Change, TextLine};

use crate::CardSnapshot;
use crate::cards;

pub fn rules_lines(card: &CardSnapshot, printed_lines: &[String]) -> Vec<TextLine> {
    let lost = card.lost_keywords();
    let lost_all = cards::CardPicture::lost_all_abilities(card);
    let printed_keywords: Vec<_> = card
        .definition
        .as_ref()
        .map_or_else(Vec::new, |definition| definition.keywords().collect());
    let known: Vec<String> = printed_keywords
        .into_iter()
        .chain(card.keywords_now())
        .chain(lost.iter().cloned())
        .map(|keyword| cards::CardPicture::keyword_words(&keyword))
        .collect();
    let mut lines: Vec<TextLine> = Vec::new();
    let mut lost_shown: Vec<String> = Vec::new();
    for raw in printed_lines {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        if lost_all {
            lines.push(TextLine {
                words: raw.to_owned(),
                change: Change::Lost,
            });
            for keyword in &lost {
                let words = cards::CardPicture::keyword_words(keyword);
                if raw.to_lowercase().contains(&words) {
                    lost_shown.push(words);
                }
            }
            continue;
        }
        let segments: Vec<&str> = raw.split(", ").collect();
        let is_keyword_list = segments.iter().all(|segment| {
            let (words, _) = cards::CardPicture::split_reminder(segment);
            known.iter().any(|name| name == &words.to_lowercase())
        });
        if is_keyword_list && segments.len() > 1 {
            for segment in &segments {
                let (words, reminder) = cards::CardPicture::split_reminder(segment);
                let lower = words.to_lowercase();
                let change = if lost
                    .iter()
                    .any(|keyword| cards::CardPicture::keyword_words(keyword) == lower)
                {
                    lost_shown.push(lower);
                    Change::Lost
                } else {
                    Change::Printed
                };
                lines.push(TextLine {
                    words: format!("{words}{reminder}"),
                    change,
                });
            }
        } else if is_keyword_list {
            let (keyword_part, _) = cards::CardPicture::split_reminder(raw);
            let lower = keyword_part.to_lowercase();
            let change =
                if lost.iter().any(|keyword| cards::CardPicture::keyword_words(keyword) == lower) {
                    lost_shown.push(lower);
                    Change::Lost
                } else {
                    Change::Printed
                };
            lines.push(TextLine {
                words: raw.to_owned(),
                change,
            });
        } else {
            lines.push(TextLine {
                words: raw.to_owned(),
                change: Change::Printed,
            });
        }
    }
    for keyword in &lost {
        let words = cards::CardPicture::keyword_words(keyword);
        if !lost_shown.contains(&words) {
            lines.push(TextLine {
                words: cards::CardPicture::capitalised(&words),
                change: Change::Lost,
            });
        }
    }
    let mut gained_seen: Vec<String> = Vec::new();
    for keyword in card.gained_keywords() {
        let words = cards::CardPicture::keyword_words(&keyword);
        if !gained_seen.contains(&words) {
            gained_seen.push(words.clone());
            lines.push(TextLine {
                words: cards::CardPicture::capitalised(&words),
                change: Change::Gained,
            });
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use mirrorworks::Change;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards::CardPicture;
    use crate::testing::PreviewCard;

    use super::rules_lines;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let lines = rules_lines(&card, &["Flying".to_owned()]);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].change, Change::Printed);
        assert_eq!(
            CardPicture::keyword_words(&verdigris_rule_engine::keywords::flying()),
            "flying"
        );
    }
}
