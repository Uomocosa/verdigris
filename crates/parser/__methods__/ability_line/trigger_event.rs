use vocabulary::THIS;
use vocabulary::abilities;
use vocabulary::effects;
use vocabulary::rules;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

pub fn trigger_event(input: &mut &str) -> ModalResult<Vec<abilities::TriggerEvent>> {
    alt((
        literal("another creature enters").map(|_| vec![effects::another_creature().enters()]),
        literal("~ deals combat damage to a player")
            .map(|_| vec![THIS.deals(rules::COMBAT_DAMAGE).to(rules::a(rules::PLAYER))]),
        literal("~ dies").map(|_| vec![THIS.dies()]),
        literal("~ attacks").map(|_| vec![THIS.attacks()]),
        literal("~ blocks or becomes blocked").map(|_| vec![THIS.blocks(), THIS.becomes_blocked()]),
        literal("~ blocks").map(|_| vec![THIS.blocks()]),
        literal("~ becomes blocked").map(|_| vec![THIS.becomes_blocked()]),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::THIS;
    use vocabulary::abilities;
    use vocabulary::effects;
    use vocabulary::rules;

    use super::trigger_event;

    #[test]
    fn test_usage() {
        let mut input = "~ dies";
        let parsed = trigger_event(&mut input).expect("dies parses");
        assert_eq!(parsed, [abilities::TriggerEvent::Dies]);
        let mut input = "~ deals combat damage to a player";
        let parsed = trigger_event(&mut input).expect("combat damage parses");
        assert_eq!(
            parsed,
            [THIS.deals(rules::COMBAT_DAMAGE).to(rules::a(rules::PLAYER))]
        );
        assert_eq!(
            effects::another_creature().enters(),
            abilities::TriggerEvent::Enters(effects::another_creature())
        );
    }

    #[test]
    fn blocks_or_becomes_blocked_yields_two_events_in_order() {
        let mut input = "~ blocks or becomes blocked";
        let parsed = trigger_event(&mut input).expect("chub toad trigger parses");
        assert_eq!(parsed, [THIS.blocks(), THIS.becomes_blocked()]);
    }
}
