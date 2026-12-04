use vocabulary::ATTACKS;
use vocabulary::BECOMES_BLOCKED;
use vocabulary::BLOCKS;
use vocabulary::DEALS_COMBAT_DAMAGE;
use vocabulary::DIES;
use vocabulary::THIS;
use vocabulary::card_text;
use vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

pub fn trigger_event(input: &mut &str) -> ModalResult<Vec<terms::TriggerEvent>> {
    alt((
        literal("another creature enters").map(|_| {
            vec![terms::TriggerEvent::from(
                card_text::another_creature().provided(vocabulary::ENTERS),
            )]
        }),
        literal("~ deals combat damage to a player").map(|_| {
            vec![terms::TriggerEvent::from(THIS.provided(
                DEALS_COMBAT_DAMAGE & card_text::player().of(card_text::recipient()),
            ))]
        }),
        literal("~ dies").map(|_| vec![terms::TriggerEvent::from(THIS.provided(DIES))]),
        literal("~ attacks").map(|_| vec![terms::TriggerEvent::from(THIS.provided(ATTACKS))]),
        literal("~ blocks or becomes blocked").map(|_| {
            vec![terms::TriggerEvent::from(
                THIS.provided(BLOCKS | BECOMES_BLOCKED),
            )]
        }),
        literal("~ blocks").map(|_| vec![terms::TriggerEvent::from(THIS.provided(BLOCKS))]),
        literal("~ becomes blocked")
            .map(|_| vec![terms::TriggerEvent::from(THIS.provided(BECOMES_BLOCKED))]),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::card_text;

    use vocabulary::THIS;
    use vocabulary::terms;

    use super::trigger_event;

    #[test]
    fn test_usage() {
        let mut input = "~ dies";
        let parsed = trigger_event(&mut input).expect("dies parses");
        assert_eq!(
            parsed,
            [terms::TriggerEvent::from(THIS.provided(vocabulary::DIES))]
        );
        let mut input = "~ deals combat damage to a player";
        let parsed = trigger_event(&mut input).expect("combat damage parses");
        assert_eq!(
            parsed,
            [terms::TriggerEvent::from(THIS.provided(
                vocabulary::DEALS_COMBAT_DAMAGE & card_text::player().of(card_text::recipient())
            ))]
        );
        assert_eq!(
            terms::TriggerEvent::from(card_text::another_creature().provided(vocabulary::ENTERS)),
            terms::TriggerEvent::from(card_text::another_creature().provided(vocabulary::ENTERS))
        );
    }

    #[test]
    fn blocks_or_becomes_blocked_is_one_trigger() {
        let mut input = "~ blocks or becomes blocked";
        let parsed = trigger_event(&mut input).expect("chub toad trigger parses");
        assert_eq!(
            parsed,
            [terms::TriggerEvent::from(THIS.provided(
                vocabulary::BLOCKS | vocabulary::BECOMES_BLOCKED
            ))]
        );
    }
}
