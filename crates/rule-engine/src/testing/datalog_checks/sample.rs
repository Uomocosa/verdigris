#[cfg(test)]
use crate::GRAVEYARD;
#[cfg(test)]
use crate::RESOLUTION_CAUSE;
#[cfg(test)]
use crate::cards;
#[cfg(test)]
use crate::events;
#[cfg(test)]
use crate::keywords;
#[cfg(test)]
use crate::rules;
#[cfg(test)]
use crate::testing;
#[cfg(test)]
use crate::turns;
#[cfg(test)]
use crate::zones;
#[cfg(test)]
use magic_vocabulary::logic::event::Event;

#[cfg(test)]
const fn agreed_sample(event: testing::EventKind, condition: rules::Condition) -> testing::Sample {
    testing::Sample {
        event,
        condition,
        known_gap: None,
    }
}

#[cfg(test)]
const fn gap_sample(
    event: testing::EventKind,
    name: &'static str,
    condition: rules::Condition,
) -> testing::Sample {
    testing::Sample {
        event,
        condition,
        known_gap: Some(name),
    }
}

#[cfg(test)]
#[rustfmt::skip]
pub fn sample(template: &rules::Condition) -> testing::Sample {
    match template {
        rules::Condition::Has(_) => agreed_sample(testing::EventKind::Play, rules::has::<cards::Tapped>().of(events::Play::CARD)),
        rules::Condition::HasKeyword(_) => agreed_sample(testing::EventKind::Play, rules::has_keyword(keywords::FLYING).of(events::Play::CARD)),
        rules::Condition::HasDesignation(_) => agreed_sample(testing::EventKind::Play, rules::Condition::HasDesignation(magic_vocabulary::RENOWNED).of(events::Play::CARD)),
        rules::Condition::PointsTo(..) => agreed_sample(testing::EventKind::Play, rules::points_to::<cards::Owner>(events::Play::PLAYER).of(events::Play::CARD)),
        rules::Condition::LinkedTo(..) => gap_sample(testing::EventKind::Play, "LinkedTo", rules::Condition::LinkedTo(magic_vocabulary::EXILED, events::Play::PLAYER.into()).of(events::Play::CARD)),
        rules::Condition::Is(_) => agreed_sample(testing::EventKind::Play, rules::is(events::Play::PLAYER.controller()).of(events::Play::CARD)),
        rules::Condition::CardType(_) => agreed_sample(testing::EventKind::Play, events::Play::CARD.is_a(magic_vocabulary::card_text::card_type(cards::CardType::Land))),
        rules::Condition::Color(_) => agreed_sample(testing::EventKind::Play, rules::Condition::from(magic_vocabulary::card_text::color(cards::Color::Green))),
        rules::Condition::Subtype(_) => agreed_sample(testing::EventKind::Play, events::Play::CARD.is_a(magic_vocabulary::card_text::subtype(magic_vocabulary::FOREST))),
        rules::Condition::Supertype(_) => agreed_sample(testing::EventKind::Play, events::Play::CARD.is_a(magic_vocabulary::card_text::supertype(cards::Supertype::Legendary))),
        rules::Condition::Spell => gap_sample(testing::EventKind::Play, "Spell", events::Play::CARD.is_a(magic_vocabulary::card_text::spell())),
        rules::Condition::RepresentedByCard => gap_sample(testing::EventKind::Play, "RepresentedByCard", magic_vocabulary::card_text::represented_by_card().of(events::Play::CARD)),
        rules::Condition::IsOneOfThesePlayers(_) => agreed_sample(testing::EventKind::Play, rules::Condition::IsOneOfThesePlayers(rules::Players::All).of(events::Play::PLAYER)),
        rules::Condition::ControlledBy(_) => gap_sample(testing::EventKind::Play, "ControlledBy", events::Play::CARD.is_a(magic_vocabulary::card_text::controlled_by(rules::YOU))),
        rules::Condition::ControlledByTarget(_) => gap_sample(testing::EventKind::Play, "ControlledByTarget", events::Play::CARD.is_a(magic_vocabulary::card_text::controlled_by(magic_vocabulary::card_text::target(1, magic_vocabulary::PLAYER)))),
        rules::Condition::OwnedBy(_) => gap_sample(testing::EventKind::Play, "OwnedBy", events::Play::CARD.is_a(magic_vocabulary::card_text::owned_by(rules::YOU))),
        rules::Condition::Enchanted => gap_sample(testing::EventKind::Play, "Enchanted", rules::Condition::Enchanted.of(events::Play::CARD)),
        rules::Condition::Characteristic(..) => agreed_sample(testing::EventKind::Play, rules::power().of(events::Play::CARD).is(rules::Value(3).or_more())),
        rules::Condition::PlayerValue(..) => agreed_sample(testing::EventKind::Play, rules::counters(magic_vocabulary::PLUS_ONE_PLUS_ONE).of(events::Play::CARD).is(rules::Value(1).or_more())),
        rules::Condition::Of(..) => agreed_sample(testing::EventKind::Play, rules::Condition::from(magic_vocabulary::card_text::color(cards::Color::Green)).of(events::Play::CARD)),
        rules::Condition::Each(..) => gap_sample(testing::EventKind::AbilityContext, "Each", rules::life().is(rules::Value(20).or_more()).of(rules::Players::You)),
        rules::Condition::AnyPlayer(..) => gap_sample(testing::EventKind::AbilityContext, "AnyPlayer", rules::life().is(rules::Value(20).or_more()).of(rules::an(rules::Players::All))),
        rules::Condition::All(_) => agreed_sample(testing::EventKind::Play, rules::Condition::from(magic_vocabulary::card_text::card_type(cards::CardType::Creature)) & rules::has::<cards::Tapped>()),
        rules::Condition::Any(_) => agreed_sample(testing::EventKind::Play, rules::main_phase()),
        rules::Condition::Not(_) => agreed_sample(testing::EventKind::Play, !rules::has::<cards::Tapped>().of(events::Play::CARD)),
        rules::Condition::True => agreed_sample(testing::EventKind::Play, rules::Condition::True),
        rules::Condition::InZone(..) => agreed_sample(testing::EventKind::Play, rules::in_zone(GRAVEYARD.of(events::Play::PLAYER)).of(events::Play::CARD)),
        rules::Condition::ZoneIs(_) => agreed_sample(testing::EventKind::MoveToZone, rules::Condition::ZoneIs(zones::ZoneName::Battlefield).of(events::MoveToZone::TO)),
        rules::Condition::InZoneOf(..) => agreed_sample(testing::EventKind::Play, rules::Condition::InZoneOf(zones::ZoneName::Battlefield, rules::Players::You)),
        rules::Condition::StepIs(_) => agreed_sample(testing::EventKind::Play, rules::step_is(turns::Step::PrecombatMain)),
        rules::Condition::DayNightIs(_) => gap_sample(testing::EventKind::Play, "DayNightIs", rules::day_night_is(turns::DayNight::Night)),
        rules::Condition::FaceIs(_) => gap_sample(testing::EventKind::Play, "FaceIs", rules::Condition::FaceIs(magic_vocabulary::terms::Face::Front)),
        rules::Condition::StackEmpty => agreed_sample(testing::EventKind::Play, rules::stack_empty()),
        rules::Condition::CouldBeginToCast => gap_sample(testing::EventKind::Play, "CouldBeginToCast", rules::Condition::CouldBeginToCast.of(events::Play::CARD)),
        rules::Condition::ActivePlayer(_) => agreed_sample(testing::EventKind::Play, rules::active_player(events::Play::PLAYER)),
        rules::Condition::HasPriority(_) => agreed_sample(testing::EventKind::Play, rules::has_priority(events::Play::PLAYER)),
        rules::Condition::ArgAmount(..) => agreed_sample(testing::EventKind::Activate, events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0))),
        rules::Condition::ArgCounter(..) => gap_sample(testing::EventKind::DealDamage, "ArgCounter", rules::Condition::ArgCounter(rules::ArgId("kind"), magic_vocabulary::TIME)),
        rules::Condition::ArgAtLeastRemainingToughness(_) => gap_sample(testing::EventKind::DealDamage, "ArgAtLeastRemainingToughness", rules::Condition::ArgAtLeastRemainingToughness(events::DealDamage::AMOUNT)),
        rules::Condition::Count(..) => gap_sample(testing::EventKind::DealDamage, "Count", rules::Condition::Count(events::DealDamage::AMOUNT, rules::Comparison::OrMore(1))),
        rules::Condition::CountOf(..) => agreed_sample(testing::EventKind::Play, rules::Condition::CountOf(Box::new(rules::Condition::from(magic_vocabulary::card_text::card_type(cards::CardType::Creature)) & rules::has::<cards::OnBattlefield>()), rules::Comparison::OrMore(6))),
        rules::Condition::ThisWay => gap_sample(testing::EventKind::MoveToZone, "ThisWay", rules::Condition::ThisWay),
        rules::Condition::CausedBy(_) => gap_sample(testing::EventKind::DealDamage, "CausedBy", rules::Condition::CausedBy(RESOLUTION_CAUSE)),
        rules::Condition::Happened(..) => agreed_sample(testing::EventKind::Play, rules::Condition::Happened(rules::EventPattern::Cast { caster: rules::Players::You }, magic_vocabulary::terms::Window::Ever)),
        rules::Condition::LandPlayAvailable(_) => agreed_sample(testing::EventKind::Play, rules::land_play_available(events::Play::PLAYER)),
        rules::Condition::EventIs(..) => gap_sample(testing::EventKind::Attack, "EventIs", rules::Condition::EventIs(events::Attack::ID, rules::ArgRef::Arg(events::Attack::ATTACKER))),
        rules::Condition::Defines(_) => gap_sample(testing::EventKind::Attack, "Defines", rules::Condition::Defines(magic_vocabulary::ATTACK.named().unwrap())),
        rules::Condition::EachAssigned(..) => gap_sample(testing::EventKind::AssignCombatDamage, "EachAssigned", rules::Condition::EachAssigned(Box::new(magic_vocabulary::card_text::permanent()), magic_vocabulary::LETHAL_DAMAGE.named().unwrap())),
        rules::Condition::ControllerIs(_) => agreed_sample(testing::EventKind::Activate, rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PLAYER))),
        rules::Condition::ActivationIsManaAbility(_) => agreed_sample(testing::EventKind::Activate, rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY)),
        rules::Condition::ActivationTiming(..) => agreed_sample(testing::EventKind::Activate, rules::Condition::ActivationTiming(events::Activate::ABILITY, magic_vocabulary::terms::Timing::Sorcery)),
        rules::Condition::ActivationPermanentKind(..) => agreed_sample(testing::EventKind::Activate, rules::Condition::ActivationPermanentKind(events::Activate::ABILITY, magic_vocabulary::terms::PermanentActivation::Untap)),
        rules::Condition::ActivationLimitIs(..) => agreed_sample(testing::EventKind::Activate, rules::Condition::ActivationLimitIs(events::Activate::ABILITY, magic_vocabulary::terms::ActivationLimit::Once)),
        rules::Condition::ActivationWasUsed(..) => agreed_sample(testing::EventKind::Activate, rules::Condition::ActivationWasUsed(events::Activate::ABILITY, magic_vocabulary::terms::Window::ThisTurn)),
        rules::Condition::PaidAlternativeCost(..) => gap_sample(testing::EventKind::Play, "PaidAlternativeCost", rules::Condition::PaidAlternativeCost(magic_vocabulary::terms::KeywordId("702.34a/flashback"), 0)),
        rules::Condition::PaidAdditionalCost(..) => gap_sample(testing::EventKind::Play, "PaidAdditionalCost", rules::Condition::PaidAdditionalCost(magic_vocabulary::terms::KeywordId("702.33a/kicker"), 0)),
        rules::Condition::EnteringChoiceMade(..) => gap_sample(testing::EventKind::Play, "EnteringChoiceMade", rules::Condition::EnteringChoiceMade(magic_vocabulary::terms::KeywordId("702.104/tribute"), 0)),
        rules::Condition::ChosenVariable(..) => gap_sample(testing::EventKind::Play, "ChosenVariable", rules::Condition::ChosenVariable(magic_vocabulary::terms::VariableName::X, rules::Comparison::OrMore(5))),
        rules::Condition::CastFromZone(_) => gap_sample(testing::EventKind::Play, "CastFromZone", rules::Condition::CastFromZone(magic_vocabulary::terms::ZoneName::Graveyard)),
        rules::Condition::Bracketed(_) => gap_sample(testing::EventKind::Play, "Bracketed", rules::Condition::Bracketed(Box::new(rules::Condition::from(magic_vocabulary::card_text::card_type(cards::CardType::Creature))))),
        rules::Condition::NameIs(_) => gap_sample(testing::EventKind::Play, "NameIs", rules::Condition::NameIs(cards::CardName("Grizzly Bears".to_owned())).of(events::Play::CARD)),
        rules::Condition::ChosenNameOf(_) => gap_sample(testing::EventKind::Play, "ChosenNameOf", rules::Condition::ChosenNameOf(rules::ArgRef::Arg(events::Play::CARD)).of(events::Play::CARD)),
        rules::Condition::SameNameAs(_) => gap_sample(testing::EventKind::Play, "SameNameAs", rules::Condition::SameNameAs(rules::ArgRef::Arg(events::Play::CARD)).of(events::Play::CARD)),
        rules::Condition::ArgLitUpOn(..) => gap_sample(testing::EventKind::Play, "ArgLitUpOn", rules::Condition::ArgLitUpOn(rules::ArgId("amount"), rules::ArgRef::Arg(events::Play::CARD))),
    }
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::testing::EventKind;

    use super::sample;

    #[test]
    fn test_usage() {
        let agreed = sample(&rules::Condition::True);
        assert_eq!(agreed.event, EventKind::Play);
        assert_eq!(agreed.known_gap, None);
        assert_eq!(agreed.condition, rules::Condition::True);
        let gap = sample(&rules::Condition::Spell);
        assert_eq!(gap.known_gap, Some("Spell"));
    }
}
