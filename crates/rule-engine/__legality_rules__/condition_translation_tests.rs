#[cfg(test)]
use bevy::prelude::Entity;
#[cfg(test)]
use frogmyr::Atom;
#[cfg(test)]
use frogmyr::Facts;
#[cfg(test)]
use frogmyr::Program;
#[cfg(test)]
use frogmyr::Value;
#[cfg(test)]
use vocabulary::logic::event::Event;

#[cfg(test)]
use crate::BATTLEFIELD;
#[cfg(test)]
use crate::GRAVEYARD;
#[cfg(test)]
use crate::HAND;
#[cfg(test)]
use crate::cards;
#[cfg(test)]
use crate::events;
#[cfg(test)]
use crate::keywords;
#[cfg(test)]
use crate::legality;
#[cfg(test)]
use crate::mana;
#[cfg(test)]
use crate::players;
#[cfg(test)]
use crate::rules;
#[cfg(test)]
use crate::testing::AZUSA_LOST_BUT_SEEKING;
#[cfg(test)]
use crate::testing::FOREST;
#[cfg(test)]
use crate::testing::GRIZZLY_BEARS;
#[cfg(test)]
use crate::testing::LLANOWAR_ELVES;
#[cfg(test)]
use crate::testing::MockGame;
#[cfg(test)]
use crate::testing::P1;
#[cfg(test)]
use crate::testing::P2;
#[cfg(test)]
use crate::testing::SPIKE_FEEDER;
#[cfg(test)]
use crate::testing::TestError;
#[cfg(test)]
use crate::testing::TestPlayer;
#[cfg(test)]
use crate::testing::WALKING_CORPSE;
#[cfg(test)]
use crate::testing::WATCHWOLF;
#[cfg(test)]
use crate::testing::WIND_DRAKE;
#[cfg(test)]
use crate::turns;
#[cfg(test)]
use crate::zones;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Play,
    Activate,
    Attack,
    DealDamage,
    MoveToZone,
    AssignCombatDamage,
    AbilityContext,
}

#[cfg(test)]
pub struct Sample {
    pub event: EventKind,
    pub condition: rules::Condition,
    pub known_gap: Option<&'static str>,
}

#[cfg(test)]
pub type SubjectCase = (Entity, players::PlayerId, bool);

#[cfg(test)]
pub type ConditionRow = (&'static str, rules::Condition, Vec<SubjectCase>);

#[cfg(test)]
pub const fn agreed_sample(event: EventKind, condition: rules::Condition) -> Sample {
    Sample {
        event,
        condition,
        known_gap: None,
    }
}

#[cfg(test)]
pub const fn gap_sample(
    event: EventKind,
    name: &'static str,
    condition: rules::Condition,
) -> Sample {
    Sample {
        event,
        condition,
        known_gap: Some(name),
    }
}

#[cfg(test)]
pub fn datalog_derived<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    condition: &rules::Condition,
) -> Result<(Facts, Atom), legality::TranslationError> {
    let (card, holder) = legality::DatalogLegality::event_refs::<E>()
        .ok_or_else(|| legality::TranslationError::Untranslatable(condition.clone()))?;
    let candidate = legality::DatalogLegality::candidate_for::<E>();
    let mut holds = Vec::new();
    let mut next_hold = 0;
    let root = legality::DatalogLegality::translate_holds(
        &condition.bind(event),
        &card,
        &holder,
        legality::DatalogLegality::CARD_VAR,
        &candidate.head,
        &mut holds,
        &mut next_hold,
    )?;
    let mut facts = legality::DatalogLegality::project_facts(answers, viewer);
    for id in E::args() {
        let value = match event.arg(*id) {
            Some(rules::ArgValue::Amount(found)) => Some(Value::Int(i64::from(found))),
            Some(rules::ArgValue::Counter(found)) => Some(Value::Sym(*found)),
            Some(rules::ArgValue::Event(found)) => Some(Value::Sym(*found)),
            _ => None,
        };
        if let Some(value) = value {
            let _ = facts.add(
                vocabulary::datalog::constants::EVENT_ARG,
                vec![Value::Sym(**id), value],
            );
        }
    }
    let mut translated = vec![candidate];
    translated.extend(holds);
    let derived = Program { rules: translated }.evaluate(&facts)?;
    Ok((derived, root))
}

#[cfg(test)]
#[rustfmt::skip]
pub fn sample(template: &rules::Condition) -> Sample {
    match template {
        rules::Condition::Has(_) => agreed_sample(EventKind::Play, rules::has::<cards::Tapped>().of(events::Play::CARD)),
        rules::Condition::HasKeyword(_) => agreed_sample(EventKind::Play, rules::has_keyword(keywords::flying().id).of(events::Play::CARD)),
        rules::Condition::HasDesignation(_) => gap_sample(EventKind::Play, "HasDesignation", rules::Condition::HasDesignation(vocabulary::RENOWNED).of(events::Play::CARD)),
        rules::Condition::PointsTo(..) => agreed_sample(EventKind::Play, rules::points_to::<cards::Owner>(events::Play::PLAYER).of(events::Play::CARD)),
        rules::Condition::Is(_) => agreed_sample(EventKind::Play, rules::is(events::Play::PLAYER.controller()).of(events::Play::CARD)),
        rules::Condition::CardType(_) => agreed_sample(EventKind::Play, rules::card_type(cards::CardType::Land).of(events::Play::CARD)),
        rules::Condition::Color(_) => agreed_sample(EventKind::Play, rules::color(cards::Color::Green)),
        rules::Condition::Subtype(_) => agreed_sample(EventKind::Play, rules::subtype(vocabulary::FOREST).of(events::Play::CARD)),
        rules::Condition::Supertype(_) => agreed_sample(EventKind::Play, rules::supertype(cards::Supertype::Legendary).of(events::Play::CARD)),
        rules::Condition::Spell => gap_sample(EventKind::Play, "Spell", rules::spell().of(events::Play::CARD)),
        rules::Condition::ControlledBy(_) => gap_sample(EventKind::Play, "ControlledBy", rules::controlled_by(rules::Players::You).of(events::Play::CARD)),
        rules::Condition::OwnedBy(_) => gap_sample(EventKind::Play, "OwnedBy", rules::owned_by(rules::Players::You).of(events::Play::CARD)),
        rules::Condition::Enchanted => gap_sample(EventKind::Play, "Enchanted", rules::enchanted().of(events::Play::CARD)),
        rules::Condition::Characteristic(..) => agreed_sample(EventKind::Play, rules::power().of(events::Play::CARD).is(rules::Value(3).or_more())),
        rules::Condition::PlayerValue(..) => agreed_sample(EventKind::Play, rules::counters(vocabulary::PLUS_ONE_PLUS_ONE).of(events::Play::CARD).is(rules::Value(1).or_more())),
        rules::Condition::Of(..) => agreed_sample(EventKind::Play, rules::color(cards::Color::Green).of(events::Play::CARD)),
        rules::Condition::Each(..) => gap_sample(EventKind::AbilityContext, "Each", rules::life().is(rules::Value(20).or_more()).of(rules::Players::You)),
        rules::Condition::AnyPlayer(..) => gap_sample(EventKind::AbilityContext, "AnyPlayer", rules::life().is(rules::Value(20).or_more()).of(rules::an(rules::Players::All))),
        rules::Condition::All(_) => agreed_sample(EventKind::Play, rules::card_type(cards::CardType::Creature) & rules::has::<cards::Tapped>()),
        rules::Condition::Any(_) => agreed_sample(EventKind::Play, rules::main_phase()),
        rules::Condition::Not(_) => agreed_sample(EventKind::Play, !rules::has::<cards::Tapped>().of(events::Play::CARD)),
        rules::Condition::True => agreed_sample(EventKind::Play, rules::Condition::True),
        rules::Condition::InZone(..) => agreed_sample(EventKind::Play, rules::in_zone(crate::GRAVEYARD.of(events::Play::PLAYER)).of(events::Play::CARD)),
        rules::Condition::ZoneIs(_) => agreed_sample(EventKind::MoveToZone, rules::Condition::ZoneIs(zones::ZoneName::Battlefield).of(events::MoveToZone::TO)),
        rules::Condition::InZoneOf(..) => agreed_sample(EventKind::Play, rules::Condition::InZoneOf(zones::ZoneName::Battlefield, rules::Players::You)),
        rules::Condition::StepIs(_) => agreed_sample(EventKind::Play, rules::step_is(turns::Step::PrecombatMain)),
        rules::Condition::StackEmpty => agreed_sample(EventKind::Play, rules::stack_empty()),
        rules::Condition::ActivePlayer(_) => agreed_sample(EventKind::Play, rules::active_player(events::Play::PLAYER)),
        rules::Condition::HasPriority(_) => agreed_sample(EventKind::Play, rules::has_priority(events::Play::PLAYER)),
        rules::Condition::ArgAmount(..) => agreed_sample(EventKind::Activate, events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0))),
        rules::Condition::ArgCounter(..) => gap_sample(EventKind::DealDamage, "ArgCounter", rules::Condition::ArgCounter(rules::ArgId("kind"), vocabulary::TIME)),
        rules::Condition::ArgAtLeastRemainingToughness(_) => gap_sample(EventKind::DealDamage, "ArgAtLeastRemainingToughness", rules::Condition::ArgAtLeastRemainingToughness(events::DealDamage::AMOUNT)),
        rules::Condition::Count(..) => gap_sample(EventKind::DealDamage, "Count", rules::Condition::Count(events::DealDamage::AMOUNT, rules::Comparison::OrMore(1))),
        rules::Condition::CountOf(..) => agreed_sample(EventKind::Play, rules::Condition::CountOf(Box::new(rules::card_type(cards::CardType::Creature) & rules::has::<cards::OnBattlefield>()), rules::Comparison::OrMore(6))),
        rules::Condition::CausedBy(_) => gap_sample(EventKind::DealDamage, "CausedBy", rules::Condition::CausedBy(crate::RESOLUTION_CAUSE)),
        rules::Condition::Happened(..) => agreed_sample(EventKind::Play, rules::Condition::Happened(rules::EventPattern::Cast { caster: rules::Players::You }, vocabulary::terms::Window::Ever)),
        rules::Condition::LandPlayAvailable(_) => agreed_sample(EventKind::Play, rules::land_play_available(events::Play::PLAYER)),
        rules::Condition::EventIs(..) => gap_sample(EventKind::Attack, "EventIs", rules::Condition::EventIs(events::Attack::ID, rules::ArgRef::Arg(events::Attack::ATTACKER))),
        rules::Condition::Defines(_) => gap_sample(EventKind::Attack, "Defines", rules::Condition::Defines(vocabulary::ATTACK.named().unwrap())),
        rules::Condition::EachAssigned(..) => gap_sample(EventKind::AssignCombatDamage, "EachAssigned", rules::Condition::EachAssigned(Box::new(vocabulary::logic::Filter::permanent()), vocabulary::LETHAL_DAMAGE.named().unwrap())),
        rules::Condition::ControllerIs(_) => agreed_sample(EventKind::Activate, rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PLAYER))),
        rules::Condition::ActivationIsManaAbility(_) => agreed_sample(EventKind::Activate, rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY)),
        rules::Condition::ActivationTiming(..) => agreed_sample(EventKind::Activate, rules::Condition::ActivationTiming(events::Activate::ABILITY, vocabulary::terms::Timing::Sorcery)),
        rules::Condition::ActivationPermanentKind(..) => agreed_sample(EventKind::Activate, rules::Condition::ActivationPermanentKind(events::Activate::ABILITY, vocabulary::terms::PermanentActivation::Untap)),
        rules::Condition::ActivationLimitIs(..) => agreed_sample(EventKind::Activate, rules::Condition::ActivationLimitIs(events::Activate::ABILITY, vocabulary::terms::ActivationLimit::Once)),
        rules::Condition::ActivationWasUsed(..) => agreed_sample(EventKind::Activate, rules::Condition::ActivationWasUsed(events::Activate::ABILITY, vocabulary::terms::Window::ThisTurn)),
        rules::Condition::PaidAlternativeCost(_) => gap_sample(EventKind::Play, "PaidAlternativeCost", rules::Condition::PaidAlternativeCost(vocabulary::terms::KeywordId("702.34a/flashback"))),
    }
}

#[cfg(test)]
pub struct SnapshotA {
    pub game: MockGame,
    pub bears: Entity,
    pub elves: Entity,
    pub azusa: Entity,
    pub drake: Entity,
    pub wolf: Entity,
    pub forest: Entity,
    pub corpse: Entity,
    pub feeder: Entity,
    pub p1: TestPlayer,
    pub p2: TestPlayer,
}

#[cfg(test)]
pub fn snapshot_a() -> Result<SnapshotA, TestError> {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, LLANOWAR_ELVES, AZUSA_LOST_BUT_SEEKING])
            .battlefield_tapped([WIND_DRAKE])
            .hand([FOREST, SPIKE_FEEDER])
            .graveyard([WALKING_CORPSE])
            .mana_pool(mana![1, G, G]),
        P2.battlefield([WATCHWOLF]).life(10),
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    let [azusa] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AZUSA_LOST_BUT_SEEKING)?;
    let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
    let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    let [corpse] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(WALKING_CORPSE)?;
    let [feeder] = game.player(p1).cards_in(HAND).exactly::<1>(SPIKE_FEEDER)?;
    game.play([p1.cast(feeder).pass_priority(), p2.pass_priority()])?;
    let [feeder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPIKE_FEEDER)?;
    game.pass_priority()?;
    assert_eq!(
        game.priority_player(),
        Some(p2.id),
        "one pass after the feeder resolves hands priority to P2"
    );
    Ok(SnapshotA {
        game,
        bears: *bears,
        elves: *elves,
        azusa: *azusa,
        drake: *drake,
        wolf: *wolf,
        forest: *forest,
        corpse: *corpse,
        feeder: *feeder,
        p1,
        p2,
    })
}

#[cfg(test)]
mod tests {
    use frogmyr::Value;

    use crate::cards;
    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::testing::TestResult;
    use crate::turns;
    use crate::zones;

    use super::ConditionRow;
    use super::EventKind;
    use super::SnapshotA;
    use super::datalog_derived;
    use super::sample;
    use super::snapshot_a;

    #[test]
    fn test_usage() {
        let agreed = sample(&rules::Condition::True);
        assert_eq!(agreed.event, EventKind::Play);
        assert_eq!(agreed.known_gap, None);
        assert_eq!(agreed.condition, rules::Condition::True);
        let gap = sample(&rules::Condition::HasDesignation(vocabulary::RENOWNED));
        assert_eq!(gap.known_gap, Some("HasDesignation"));
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_per_condition_kind() -> TestResult {
        let SnapshotA { mut game, bears, elves, azusa, drake, wolf, forest, corpse, feeder, p1, p2 } = snapshot_a()?;
        let rows: Vec<ConditionRow> = vec![
            ("Has", rules::has::<cards::Tapped>(), vec![(drake, p1.id, true), (bears, p1.id, false)]),
            ("HasKeyword", rules::has_keyword(keywords::flying().id), vec![(drake, p1.id, true), (bears, p1.id, false), (elves, p1.id, false)]),
            ("PointsTo", rules::points_to::<cards::Owner>(events::Play::PLAYER), vec![(bears, p1.id, true), (wolf, p1.id, false), (bears, p2.id, false)]),
            ("Is", rules::is(events::Play::PLAYER.controller()), vec![(bears, p1.id, false), (wolf, p1.id, false)]),
            ("CardType", rules::card_type(cards::CardType::Land), vec![(forest, p1.id, true), (bears, p1.id, false), (corpse, p1.id, false)]),
            ("Color", rules::color(cards::Color::Green), vec![(bears, p1.id, true), (drake, p1.id, false)]),
            ("Subtype", rules::subtype(vocabulary::FOREST), vec![(forest, p1.id, true), (bears, p1.id, false)]),
            ("Supertype", rules::supertype(cards::Supertype::Legendary), vec![(azusa, p1.id, true), (bears, p1.id, false)]),
            ("Characteristic", rules::power().is(rules::Value(3).or_more()), vec![(wolf, p1.id, true), (bears, p1.id, false)]),
            ("PlayerValue", rules::counters(vocabulary::PLUS_ONE_PLUS_ONE).is(rules::Value(1).or_more()), vec![(feeder, p1.id, true), (bears, p1.id, false)]),
            ("Of", rules::Condition::True.of(events::Play::CARD), vec![(bears, p1.id, true), (drake, p1.id, false)]),
            ("All", rules::card_type(cards::CardType::Creature) & rules::has::<cards::Tapped>(), vec![(drake, p1.id, true), (bears, p1.id, false), (forest, p1.id, false)]),
            ("Any", rules::main_phase(), vec![(bears, p1.id, true), (wolf, p2.id, true)]),
            ("Not", !rules::Condition::True, vec![(bears, p1.id, true), (drake, p1.id, false)]),
            ("True", rules::Condition::True, vec![(bears, p1.id, true), (forest, p2.id, true)]),
            ("InZone", rules::in_zone(crate::GRAVEYARD.of(events::Play::PLAYER)), vec![(corpse, p1.id, true), (bears, p1.id, false), (corpse, p2.id, false)]),
            ("StepIs", rules::step_is(turns::Step::PrecombatMain), vec![(bears, p1.id, true), (forest, p2.id, true)]),
            ("StackEmpty", rules::stack_empty(), vec![(bears, p1.id, true), (forest, p1.id, true)]),
            ("ActivePlayer", rules::active_player(events::Play::PLAYER), vec![(bears, p1.id, true), (bears, p2.id, false)]),
            ("HasPriority", rules::has_priority(events::Play::PLAYER), vec![(bears, p2.id, true), (bears, p1.id, false)]),
            ("LandPlayAvailable", rules::land_play_available(events::Play::PLAYER), vec![(forest, p1.id, true), (forest, p2.id, true)]),
            ("CountOf", rules::Condition::CountOf(Box::new(rules::card_type(cards::CardType::Creature)), rules::Comparison::Exactly(1)), vec![(bears, p1.id, true), (forest, p2.id, true)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, template, subjects) in &rows {
                let sampled = sample(template);
                assert_eq!(
                    sampled.event,
                    EventKind::Play,
                    "{name}: the J1 sample for this variant must be a Play condition"
                );
                assert_eq!(
                    sampled.known_gap, None,
                    "{name}: the J1 agree kinds have no known gap"
                );
                for (subject, holder, expected) in subjects {
                    let event = events::Play {
                        card: *subject,
                        player: *holder,
                    };
                    let rust = answers.eval(&sampled.condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Play>(
                        answers,
                        &event,
                        p1.id,
                        &sampled.condition,
                    ) {
                        Ok(found) => found,
                        Err(error) => {
                            panic!("{name}: datalog translation failed: {error:?}")
                        }
                    };
                    let datalog = derived.contains(
                        &root.rel,
                        &[
                            Value::Entity(subject.to_bits()),
                            Value::Entity(holder.to_bits()),
                        ],
                    );
                    assert_eq!(
                        rust, datalog,
                        "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?}"
                    );
                    assert_eq!(
                        rust, *expected,
                        "{name}: unexpected value for subject {subject:?} holder {holder:?}"
                    );
                }
            }
        })
        .unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "disagreement: InZoneOf: rust=false datalog=true because YOU is AbilityContext::SPELL_OR_ABILITY.controller() (crates/vocabulary/src/terms/arg_ref.rs:33), unresolved on a Play event (crates/rule-engine/mtds/rules/eval_in_zone_of.rs:15-19, crates/vocabulary/src/logic/players.rs:38), while Datalog maps InZoneOf(You) to the holder var (crates/rule-engine/mtds/datalog_legality/translate_condition.rs:90)"]
    fn in_zone_of_you_disagrees_on_play() -> TestResult {
        let SnapshotA {
            mut game,
            bears,
            forest,
            wolf,
            p1,
            p2,
            ..
        } = snapshot_a()?;
        let template =
            rules::Condition::InZoneOf(zones::ZoneName::Battlefield, rules::Players::You);
        let sampled = sample(&template);
        game.read_rules(|answers, _legal| {
            for (subject, holder, expected) in [
                (bears, p1.id, true),
                (forest, p1.id, false),
                (wolf, p1.id, false),
                (wolf, p2.id, true),
            ] {
                let event = events::Play {
                    card: subject,
                    player: holder,
                };
                let rust = answers.eval(&sampled.condition, &event, Some(subject));
                let (derived, root) = match datalog_derived::<events::Play>(
                    answers,
                    &event,
                    p1.id,
                    &sampled.condition,
                ) {
                    Ok(found) => found,
                    Err(error) => panic!("InZoneOf: datalog translation failed: {error:?}"),
                };
                let datalog = derived.contains(
                    &root.rel,
                    &[
                        Value::Entity(subject.to_bits()),
                        Value::Entity(holder.to_bits()),
                    ],
                );
                assert_eq!(
                    rust, datalog,
                    "InZoneOf: Rust and Datalog disagree for subject {subject:?} holder {holder:?}"
                );
                assert_eq!(
                    rust, expected,
                    "InZoneOf: unexpected value for subject {subject:?} holder {holder:?}"
                );
            }
        })
        .unwrap();
        Ok(())
    }
}
