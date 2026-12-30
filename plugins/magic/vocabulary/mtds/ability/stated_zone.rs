use crate::logic;
use crate::terms;

pub fn stated_zone(ability: &logic::Ability) -> Option<terms::ZoneName> {
    match ability {
        logic::Ability::Triggered(triggered) => triggered.functions_in,
        logic::Ability::Activated(activated) => Some(match &**activated {
            terms::ActivatedAbility::Mana { zone, .. }
            | terms::ActivatedAbility::Effect { zone, .. } => *zone,
        }),
        logic::Ability::Static(terms::StaticAbility::Continuous(continuous)) => {
            continuous.functions_in
        }
        logic::Ability::Spell(_) | logic::Ability::Static(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::THIS;
    use crate::card_text;
    use crate::creature;
    use crate::keywords::flying;
    use crate::logic;
    use crate::terms;

    use super::stated_zone;

    #[test]
    fn test_usage() {
        let activated = logic::Ability::from(
            card_text::activated(card_text::tap(THIS), card_text::draw(1)).functions_in(GRAVEYARD),
        );
        assert_eq!(
            stated_zone(&activated),
            Some(terms::ZoneName::Graveyard),
            "702.178b: an activated ability states its zone with .from(..)"
        );
        let continuous =
            logic::Ability::from(card_text::all(creature()).gain(flying()).functions_in(HAND));
        assert_eq!(stated_zone(&continuous), Some(terms::ZoneName::Hand));
        assert_eq!(stated_zone(&logic::Ability::from(flying())), None);
    }
}
