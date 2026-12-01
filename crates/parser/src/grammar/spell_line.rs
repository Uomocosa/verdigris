use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::ascii::digit1;
use winnow::combinator::{cut_err, eof, terminated};
use winnow::token::{literal, one_of};

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct SpellLine(pub String);

impl SpellLine {
    pub(crate) fn from_card_line(name: &str, line: &str) -> Self {
        Self(line.replace(name, "~"))
    }
}

#[rustfmt::skip]
impl SpellLine {
    pub(crate) fn effect(&self) -> Result<effects::Effect, usize> { terminated(Self::spell_effect, eof).parse(self.as_str()).map_err(|error| error.offset()) }
}

impl SpellLine {
    pub(crate) fn bolt(input: &mut &str) -> ModalResult<effects::Effect> {
        literal("~").parse_next(input)?;
        cut_err(Self::bolt_rest).parse_next(input)
    }

    pub(crate) fn destroy(input: &mut &str) -> ModalResult<effects::Effect> {
        literal("Destroy").parse_next(input)?;
        cut_err(Self::destroy_rest).parse_next(input)
    }

    pub(crate) fn counter(input: &mut &str) -> ModalResult<effects::Effect> {
        literal("Counter").parse_next(input)?;
        cut_err(Self::counter_rest).parse_next(input)
    }

    pub(crate) fn draw(input: &mut &str) -> ModalResult<effects::Effect> {
        literal("Draw").parse_next(input)?;
        cut_err(Self::draw_rest).parse_next(input)
    }

    pub(crate) fn targeted(input: &mut &str) -> ModalResult<effects::Effect> {
        literal("Target").parse_next(input)?;
        cut_err(Self::targeted_rest).parse_next(input)
    }

    pub(crate) fn create(input: &mut &str) -> ModalResult<effects::Effect> {
        literal("Create").parse_next(input)?;
        cut_err(Self::create_rest).parse_next(input)
    }

    pub(crate) fn signed(input: &mut &str) -> ModalResult<i32> {
        let sign = one_of(['+', '-']).parse_next(input)?;
        let magnitude = digit1.try_map(|digits: &str| digits.parse::<i32>()).parse_next(input)?;
        Ok(if sign == '-' {
            magnitude.saturating_neg()
        } else {
            magnitude
        })
    }
}

#[atomic_delegates]
impl SpellLine {
    pub(crate) fn spell_effect(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn bolt_rest(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn destroy_rest(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn counter_rest(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn draw_rest(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn targeted_rest(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn spell_filter(input: &mut &str) -> ModalResult<effects::Filter> {}

    pub(crate) fn create_rest(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn token_kind(input: &mut &str) -> ModalResult<effects::TokenDefinition> {}

    pub(crate) fn number(input: &mut &str) -> ModalResult<u32> {}

    pub(crate) fn word_number(input: &mut &str) -> ModalResult<u32> {}

    pub(crate) fn loses_life_phrase(input: &mut &str) -> ModalResult<effects::Effect> {}

    pub(crate) fn gets_counters_phrase(input: &mut &str) -> ModalResult<effects::Effect> {}
}

#[cfg(test)]
mod tests {
    use vocabulary::POISON;
    use vocabulary::cards;
    use vocabulary::effects;
    use vocabulary::rules;
    use vocabulary::terms;

    use crate::grammar;

    #[test]
    fn test_usage() {
        let line = grammar::spell_line::SpellLine::from_card_line("Divination", "Draw two cards.");
        assert_eq!(line.as_str(), "Draw two cards.");
        assert_eq!(line.effect().expect("divination parses"), effects::draw(2));
    }

    #[test]
    fn damage_destroy_and_counter_match_their_reference_builders() {
        let parsed = |name: &str, text: &str| {
            grammar::spell_line::SpellLine::from_card_line(name, text)
                .effect()
                .expect("the spell line parses")
        };
        assert_eq!(
            parsed(
                "Lightning Bolt",
                "Lightning Bolt deals 3 damage to any target."
            ),
            rules::This.deals(rules::damage(3)).to(effects::target(1, effects::any_target()))
        );
        assert_eq!(
            parsed("Murder", "Destroy target creature."),
            effects::destroy(effects::target(1, effects::creature()))
        );
        assert_eq!(
            parsed("Doom Blade", "Destroy target nonblack creature."),
            effects::destroy(effects::target(1, effects::nonblack_creature()))
        );
        assert_eq!(
            parsed("Demystify", "Destroy target enchantment."),
            effects::destroy(effects::target(1, effects::enchantment()))
        );
        assert_eq!(
            parsed("Cancel", "Counter target spell."),
            effects::counter(effects::target(1, effects::spell()))
        );
        assert_eq!(
            parsed("Negate", "Counter target noncreature spell."),
            effects::counter(effects::target(1, effects::noncreature_spell()))
        );
        assert_eq!(
            parsed("Essence Scatter", "Counter target creature spell."),
            effects::counter(effects::target(1, effects::creature_spell()))
        );
        assert_eq!(
            parsed("Dispel", "Counter target instant spell."),
            effects::counter(effects::target(1, effects::instant_spell()))
        );
    }

    #[test]
    fn targeted_draw_discard_mill_and_boosts_match_their_reference_builders() {
        let parsed = |name: &str, text: &str| {
            grammar::spell_line::SpellLine::from_card_line(name, text)
                .effect()
                .expect("the spell line parses")
        };
        assert_eq!(parsed("Divination", "Draw two cards."), effects::draw(2));
        assert_eq!(
            parsed("Mind Rot", "Target player discards two cards."),
            effects::target(1, rules::PLAYER).discard(2)
        );
        assert_eq!(
            parsed("Tome Scour", "Target player mills five cards."),
            effects::target(1, rules::PLAYER).mill(5)
        );
        assert_eq!(
            parsed(
                "Sign in Blood",
                "Target player draws two cards and loses 2 life."
            ),
            effects::target(1, rules::PLAYER).do_(effects::draw(2) & effects::lose_life(2))
        );
        assert_eq!(
            parsed(
                "Caress of Phyrexia",
                "Target player draws three cards, loses 3 life, and gets three poison counters."
            ),
            effects::target(1, rules::PLAYER).do_(
                effects::draw(3)
                    & effects::lose_life(3)
                    & effects::get(terms::CounterAmount {
                        count: 3,
                        kind: POISON,
                    })
            )
        );
        assert_eq!(
            parsed("Disfigure", "Target creature gets -2/-2 until end of turn."),
            effects::target(1, effects::creature()).get(cards::PowerToughness {
                power: -2,
                toughness: -2
            })
        );
        assert_eq!(
            parsed(
                "Giant Growth",
                "Target creature gets +3/+3 until end of turn."
            ),
            effects::target(1, effects::creature()).get(cards::PowerToughness {
                power: 3,
                toughness: 3
            })
        );
    }

    #[test]
    fn unknown_spell_lines_report_the_stopping_offset() {
        let line =
            grammar::spell_line::SpellLine::from_card_line("Goblin King", "Destroy target goblin.");
        assert_eq!(line.effect(), Err(15));
        let line = grammar::spell_line::SpellLine::from_card_line("Hawk", "Flying.");
        assert!(line.effect().is_err());
    }
}
