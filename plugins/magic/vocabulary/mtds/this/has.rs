use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

pub fn has(_: terms::This, ability: impl Into<logic::Ability>) -> terms::Continuous {
    let ability: logic::Ability = ability.into();
    let stated_zone = ability.stated_zone();
    let continuous = card_text::all(THIS).gain(ability);
    match stated_zone {
        Some(zone) if zone != terms::ZoneName::Battlefield => continuous.functions_in(zone),
        _ => continuous,
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::THIS;
    use crate::card_text;
    use crate::keywords::flying;
    use crate::logic;
    use crate::terms;

    use super::has;

    #[test]
    fn test_usage() {
        let continuous = has(THIS, flying());
        assert_eq!(continuous.filter, logic::Filter::from(THIS));
        assert_eq!(
            continuous.modification,
            terms::Modification::Characteristic(terms::Layered::GainKeyword(flying())),
            "702.178a: this object has the ability, creature or not"
        );
        assert_eq!(continuous.functions_in, None);

        let from_graveyard = has(
            THIS,
            logic::Ability::from(
                card_text::activated(card_text::tap(THIS), card_text::draw(1))
                    .functions_in(GRAVEYARD),
            ),
        );
        assert_eq!(
            from_graveyard.functions_in,
            Some(terms::ZoneName::Graveyard),
            "702.178b: the granting ability functions from the zone the granted ability states"
        );
        assert_eq!(from_graveyard.filter, logic::Filter::from(THIS));
    }
}
