use crate::logic;
use crate::terms;

pub const fn splice_onto(
    _: terms::This,
    quality: logic::Filter,
    cost: logic::Mana,
) -> logic::Splice {
    logic::Splice {
        quality,
        cost,
        functions_in: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::ARCANE;
    use crate::THIS;
    use crate::card_text;
    use crate::cost;
    use crate::logic;

    use super::splice_onto;

    #[test]
    fn test_usage() {
        let splice = splice_onto(THIS, card_text::subtype(ARCANE), cost![1, R]);
        assert_eq!(splice.quality, card_text::subtype(ARCANE));
        assert_eq!(splice.cost, cost![1, R]);
        assert_eq!(splice.functions_in, None);
        assert_eq!(
            THIS.splice_onto(card_text::subtype(ARCANE), cost![1, R]),
            logic::Splice {
                quality: card_text::subtype(ARCANE),
                cost: cost![1, R],
                functions_in: None,
            },
            "702.47a: splice onto Arcane for one generic and one red mana"
        );
    }
}
