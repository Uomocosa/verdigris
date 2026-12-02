use crate::events;
use crate::terms;

pub fn cast_spells_as_though_they_had_flash(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::cast::SORCERY_TIMING),
            change: terms::Change::AsThough {
                holder: events::Cast::CASTER.into(),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::cast_spells_as_though_they_had_flash;

    #[test]
    fn test_usage() {
        let ability = cast_spells_as_though_they_had_flash(&card_text::you());
        assert_eq!(
            ability.filter,
            logic::Filter::player() & logic::Filter::controlled_by(YOU)
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::SORCERY_TIMING),
                change: terms::Change::AsThough {
                    holder: events::Cast::CASTER.into(),
                },
            })
        );
    }
}
