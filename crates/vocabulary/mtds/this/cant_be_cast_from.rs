use crate::events;
use crate::logic;
use crate::terms;

pub fn cant_be_cast_from(_: terms::This, condition: &logic::Condition) -> terms::Modification {
    logic::EventRule::new::<events::Cast>(events::Cast::SPELL)
        .forbid(condition.substitute_this(events::Cast::SPELL))
        .citing(logic::RestrictionId::rule(""))
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::THIS;
    use crate::card_text::{any_zone_other_than, casting};
    use crate::definitions::{caster, spell_being_cast};
    use crate::logic;
    use crate::terms;

    use super::cant_be_cast_from;

    #[test]
    fn test_usage() {
        let built: terms::Modification = THIS.cant_be_cast_from(&any_zone_other_than(GRAVEYARD));
        let written: terms::Modification = THIS
            .cant_be(casting())
            .as_long_as(&!spell_being_cast().is_in(GRAVEYARD.of(caster())))
            .per(logic::RestrictionId::rule(""));
        assert_eq!(built, written);
        assert_eq!(
            cant_be_cast_from(THIS, &any_zone_other_than(GRAVEYARD)),
            written
        );
    }
}
