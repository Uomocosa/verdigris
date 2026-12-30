use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use magic_vocabulary::logic;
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
    pub(crate) fn effect(&self) -> Result<logic::Effect, usize> { terminated(Self::spell_effect, eof).parse(self.as_str()).map_err(|error| error.offset()) }
}

impl SpellLine {
    pub(crate) fn bolt(input: &mut &str) -> ModalResult<logic::Effect> {
        literal("~").parse_next(input)?;
        cut_err(Self::bolt_rest).parse_next(input)
    }

    pub(crate) fn destroy(input: &mut &str) -> ModalResult<logic::Effect> {
        literal("Destroy").parse_next(input)?;
        cut_err(Self::destroy_rest).parse_next(input)
    }

    pub(crate) fn counter(input: &mut &str) -> ModalResult<logic::Effect> {
        literal("Counter").parse_next(input)?;
        cut_err(Self::counter_rest).parse_next(input)
    }

    pub(crate) fn draw(input: &mut &str) -> ModalResult<logic::Effect> {
        literal("Draw").parse_next(input)?;
        cut_err(Self::draw_rest).parse_next(input)
    }

    pub(crate) fn targeted(input: &mut &str) -> ModalResult<logic::Effect> {
        literal("Target").parse_next(input)?;
        cut_err(Self::targeted_rest).parse_next(input)
    }

    pub(crate) fn create(input: &mut &str) -> ModalResult<logic::Effect> {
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
    pub(crate) fn spell_effect(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn bolt_rest(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn destroy_rest(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn counter_rest(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn draw_rest(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn targeted_rest(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn spell_filter(input: &mut &str) -> ModalResult<logic::Filter> {}

    pub(crate) fn create_rest(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn token_kind(input: &mut &str) -> ModalResult<logic::TokenDefinition> {}

    pub(crate) fn number(input: &mut &str) -> ModalResult<u32> {}

    pub(crate) fn word_number(input: &mut &str) -> ModalResult<u32> {}

    pub(crate) fn loses_life_phrase(input: &mut &str) -> ModalResult<logic::Effect> {}

    pub(crate) fn gets_counters_phrase(input: &mut &str) -> ModalResult<logic::Effect> {}
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::PLAYER;
    use magic_vocabulary::card_text;
    use magic_vocabulary::terms;

    use magic_vocabulary::POISON;

    use crate::grammar;

    #[test]
    fn test_usage() {
        let line = grammar::spell_line::SpellLine::from_card_line("Divination", "Draw two cards.");
        assert_eq!(line.as_str(), "Draw two cards.");
        assert_eq!(
            line.effect().expect("divination parses"),
            card_text::draw(2)
        );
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
            terms::This
                .deal(card_text::damage(3))
                .to(card_text::target(1, card_text::any_target()))
        );
        assert_eq!(
            parsed("Murder", "Destroy target creature."),
            card_text::destroy(card_text::target(1, card_text::creature()))
        );
        assert_eq!(
            parsed("Doom Blade", "Destroy target nonblack creature."),
            card_text::destroy(card_text::target(
                1,
                card_text::creature() & !card_text::black()
            ))
        );
        assert_eq!(
            parsed("Demystify", "Destroy target enchantment."),
            card_text::destroy(card_text::target(1, card_text::enchantment()))
        );
        assert_eq!(
            parsed("Cancel", "Counter target spell."),
            card_text::counter(card_text::target(1, card_text::spell()))
        );
        assert_eq!(
            parsed("Negate", "Counter target noncreature spell."),
            card_text::counter(card_text::target(
                1,
                card_text::spell() & !magic_vocabulary::CREATURE
            ))
        );
        assert_eq!(
            parsed("Essence Scatter", "Counter target creature spell."),
            card_text::counter(card_text::target(
                1,
                card_text::spell() & magic_vocabulary::CREATURE
            ))
        );
        assert_eq!(
            parsed("Dispel", "Counter target instant spell."),
            card_text::counter(card_text::target(
                1,
                card_text::spell() & magic_vocabulary::INSTANT
            ))
        );
    }

    #[test]
    fn targeted_draw_discard_mill_and_boosts_match_their_reference_builders() {
        let parsed = |name: &str, text: &str| {
            grammar::spell_line::SpellLine::from_card_line(name, text)
                .effect()
                .expect("the spell line parses")
        };
        assert_eq!(parsed("Divination", "Draw two cards."), card_text::draw(2));
        assert_eq!(
            parsed("Mind Rot", "Target player discards two cards."),
            card_text::target(1, PLAYER).discard(2)
        );
        assert_eq!(
            parsed("Tome Scour", "Target player mills five cards."),
            card_text::target(1, PLAYER).mill(5)
        );
        assert_eq!(
            parsed(
                "Sign in Blood",
                "Target player draws two cards and loses 2 life."
            ),
            card_text::target(1, PLAYER).do_(card_text::draw(2) & card_text::lose_life(2))
        );
        assert_eq!(
            parsed(
                "Caress of Phyrexia",
                "Target player draws three cards, loses 3 life, and gets three poison counters."
            ),
            card_text::target(1, PLAYER).do_(
                card_text::draw(3)
                    & card_text::lose_life(3)
                    & card_text::get(terms::CounterAmount {
                        count: 3.into(),
                        kind: POISON,
                    }),
            )
        );
        assert_eq!(
            parsed("Disfigure", "Target creature gets -2/-2 until end of turn."),
            card_text::target(1, card_text::creature())
                .get(terms::PowerToughness {
                    power: -2,
                    toughness: -2
                })
                .until_end_of_turn()
        );
        assert_eq!(
            parsed(
                "Giant Growth",
                "Target creature gets +3/+3 until end of turn."
            ),
            card_text::target(1, card_text::creature())
                .get(terms::PowerToughness {
                    power: 3,
                    toughness: 3
                })
                .until_end_of_turn()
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
