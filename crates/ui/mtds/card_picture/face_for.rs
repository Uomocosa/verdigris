use mirrorworks::{Badge, CardFace, Change, Counter, Shape, TextLine};

use crate::CardSnapshot;
use crate::cards::{self, PrintedCard};

pub fn face_for(
    card: &CardSnapshot,
    shape: Shape,
    printed: Option<&PrintedCard>,
    printed_lines: &[String],
) -> CardFace {
    let battlefield = shape == Shape::Battlefield;
    let type_line_words = card.current_type_line();
    let type_change = if type_line_words == card.type_line() {
        Change::Printed
    } else {
        Change::Gained
    };
    let power_toughness = if card.is_creature() {
        card.power_toughness().map(|pt| TextLine {
            words: format!("{}/{}", pt.power, pt.toughness),
            change: if card.is_buffed() {
                Change::Raised
            } else if card.is_weakened() {
                Change::Lowered
            } else {
                Change::Printed
            },
        })
    } else {
        None
    };
    let mut badges: Vec<Badge> = Vec::new();
    if battlefield {
        for keyword in card.keywords_now() {
            if let Some(badge) = cards::CardPicture::badge_for(&keyword)
                && !badges.contains(&badge)
            {
                badges.push(badge);
            }
        }
    }
    CardFace {
        name: card.name().to_owned(),
        frame: cards::CardPicture::frame_for(card, shape),
        mana_cost: card
            .mana_cost()
            .iter()
            .map(|symbol| cards::CardPicture::symbol_name(*symbol))
            .collect(),
        type_line: TextLine {
            words: type_line_words,
            change: type_change,
        },
        rules_text: cards::CardPicture::rules_lines(card, printed_lines),
        flavor_text: printed.and_then(|data| data.flavor_text.clone()),
        power_toughness,
        badges,
        counters: card
            .counter_labels()
            .iter()
            .map(|counter| Counter {
                label: counter.label.clone(),
                amount: i32::try_from(counter.amount).unwrap_or(i32::MAX),
            })
            .collect(),
        is_tapped: battlefield && card.is_tapped(),
        credits: printed.and_then(cards::CardPicture::credits_for),
    }
}

#[cfg(test)]
mod tests {
    use mirrorworks::Shape;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::testing::PreviewCard;

    use super::face_for;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let face = face_for(&card, Shape::Battlefield, None, &[]);
        assert_eq!(face.name, "Grizzly Bears");
    }
}
