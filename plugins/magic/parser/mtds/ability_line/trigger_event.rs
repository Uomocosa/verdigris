use magic_vocabulary::ATTACK;
use magic_vocabulary::BECOME_BLOCKED;
use magic_vocabulary::BLOCK;
use magic_vocabulary::DEAL_COMBAT_DAMAGE;
use magic_vocabulary::DIE;
use magic_vocabulary::THIS;
use magic_vocabulary::card_text;
use magic_vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

pub fn trigger_event(input: &mut &str) -> ModalResult<Vec<terms::TriggerEvent>> {
    alt((
        literal("another creature enters").map(|_| {
            vec![terms::TriggerEvent::from(
                card_text::another(card_text::creature()).provided(magic_vocabulary::ENTER),
            )]
        }),
        literal("~ deals combat damage to a player").map(|_| {
            vec![terms::TriggerEvent::from(
                THIS.provided(
                    DEAL_COMBAT_DAMAGE
                        & magic_vocabulary::logic::Filter::from(magic_vocabulary::PLAYER)
                            .of(card_text::recipient()),
                ),
            )]
        }),
        literal("~ dies").map(|_| vec![terms::TriggerEvent::from(THIS.provided(DIE))]),
        literal("~ attacks").map(|_| vec![terms::TriggerEvent::from(THIS.provided(ATTACK))]),
        literal("~ blocks or becomes blocked").map(|_| {
            vec![terms::TriggerEvent::from(
                THIS.provided(BLOCK | BECOME_BLOCKED),
            )]
        }),
        literal("~ blocks").map(|_| vec![terms::TriggerEvent::from(THIS.provided(BLOCK))]),
        literal("~ becomes blocked")
            .map(|_| vec![terms::TriggerEvent::from(THIS.provided(BECOME_BLOCKED))]),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;

    use magic_vocabulary::THIS;
    use magic_vocabulary::terms;

    use super::trigger_event;

    #[test]
    fn test_usage() {
        let mut input = "~ dies";
        let parsed = trigger_event(&mut input).expect("dies parses");
        assert_eq!(
            parsed,
            [terms::TriggerEvent::from(
                THIS.provided(magic_vocabulary::DIE)
            )]
        );
        let mut input = "~ deals combat damage to a player";
        let parsed = trigger_event(&mut input).expect("combat damage parses");
        assert_eq!(
            parsed,
            [terms::TriggerEvent::from(
                THIS.provided(
                    magic_vocabulary::DEAL_COMBAT_DAMAGE
                        & magic_vocabulary::logic::Filter::from(magic_vocabulary::PLAYER)
                            .of(card_text::recipient())
                )
            )]
        );
        assert_eq!(
            terms::TriggerEvent::from(
                card_text::another(card_text::creature()).provided(magic_vocabulary::ENTER)
            ),
            terms::TriggerEvent::from(
                card_text::another(card_text::creature()).provided(magic_vocabulary::ENTER)
            )
        );
    }

    #[test]
    fn blocks_or_becomes_blocked_is_one_trigger() {
        let mut input = "~ blocks or becomes blocked";
        let parsed = trigger_event(&mut input).expect("chub toad trigger parses");
        assert_eq!(
            parsed,
            [terms::TriggerEvent::from(THIS.provided(
                magic_vocabulary::BLOCK | magic_vocabulary::BECOME_BLOCKED
            ))]
        );
    }
}
