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
use crate::testing::Card;
#[cfg(test)]
use crate::testing::DISOWNED_ANCESTOR;
#[cfg(test)]
use crate::testing::FOREST;
#[cfg(test)]
use crate::testing::GRIZZLY_BEARS;
#[cfg(test)]
use crate::testing::HATEFLAYER;
#[cfg(test)]
use crate::testing::LIGHTNING_BOLT;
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
use crate::testing::TYPHOID_RATS;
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
pub type ActivateCase = (Entity, players::PlayerId, u32, bool);

#[cfg(test)]
pub type ActivateConditionRow = (&'static str, rules::Condition, Vec<ActivateCase>);

#[cfg(test)]
pub const USHER_OF_THE_FALLEN: Card =
    Card::from_reference(vocabulary::testing::USHER_OF_THE_FALLEN);

#[cfg(test)]
pub const HAZARD_OF_THE_DUNES: Card =
    Card::from_reference(vocabulary::testing::HAZARD_OF_THE_DUNES);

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
pub fn translate_holds_unbound<E: Event>(
    condition: &rules::Condition,
) -> Result<Atom, legality::TranslationError> {
    let (card, holder) = legality::DatalogLegality::event_refs::<E>()
        .ok_or_else(|| legality::TranslationError::Untranslatable(condition.clone()))?;
    let candidate = legality::DatalogLegality::candidate_for::<E>();
    let mut holds = Vec::new();
    let mut next_hold = 0;
    legality::DatalogLegality::translate_holds(
        condition,
        &card,
        &holder,
        legality::DatalogLegality::CARD_VAR,
        &candidate.head,
        &mut holds,
        &mut next_hold,
    )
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
pub struct SnapshotAPrime {
    pub game: MockGame,
    pub bears: Entity,
    pub wolf: Entity,
    pub p1: TestPlayer,
    pub p2: TestPlayer,
}

#[cfg(test)]
pub fn snapshot_a_prime() -> Result<SnapshotAPrime, TestError> {
    let (game, [p1, p2]) = MockGame::builder()
        .turn(2, turns::Step::Upkeep)
        .players([P1.battlefield([GRIZZLY_BEARS]), P2.battlefield([WATCHWOLF])]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    Ok(SnapshotAPrime {
        game,
        bears: *bears,
        wolf: *wolf,
        p1,
        p2,
    })
}

#[cfg(test)]
pub struct SnapshotB {
    pub game: MockGame,
    pub bolt: Entity,
    pub bears: Entity,
    pub p1: TestPlayer,
    pub p2: TestPlayer,
}

#[cfg(test)]
pub fn snapshot_b() -> Result<SnapshotB, TestError> {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p1.cast(bolt).targeting(p2)])?;
    let [bolt] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
    Ok(SnapshotB {
        game,
        bolt: *bolt,
        bears: *bears,
        p1,
        p2,
    })
}

#[cfg(test)]
pub struct SnapshotC {
    pub game: MockGame,
    pub elves: Entity,
    pub ancestor: Entity,
    pub hateflayer: Entity,
    pub usher: Entity,
    pub hazard: Entity,
    pub bears: Entity,
    pub p1: TestPlayer,
    pub p2: TestPlayer,
}

#[cfg(test)]
pub fn snapshot_c() -> Result<SnapshotC, TestError> {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([
            LLANOWAR_ELVES,
            DISOWNED_ANCESTOR,
            HATEFLAYER,
            USHER_OF_THE_FALLEN,
            HAZARD_OF_THE_DUNES,
            GRIZZLY_BEARS,
        ])
        .mana_pool(mana![1, B]),
        P2,
    ]);
    let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
    let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
    let [usher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(USHER_OF_THE_FALLEN)?;
    let [hazard] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HAZARD_OF_THE_DUNES)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.activate_ability(ancestor.activated_ability())])?;
    game.tick();
    Ok(SnapshotC {
        game,
        elves: *elves,
        ancestor: *ancestor,
        hateflayer: *hateflayer,
        usher: *usher,
        hazard: *hazard,
        bears: *bears,
        p1,
        p2,
    })
}

#[cfg(test)]
pub struct SnapshotCombat {
    pub game: MockGame,
    pub rats: Entity,
    pub blocker: Entity,
    pub bystander: Entity,
    pub p1: TestPlayer,
}

#[cfg(test)]
pub fn snapshot_combat() -> Result<SnapshotCombat, TestError> {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TYPHOID_RATS]),
        P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
    ]);
    let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
    let [blocker, bystander] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rats]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(blocker, rats)])])?;
    Ok(SnapshotCombat {
        game,
        rats: *rats,
        blocker: *blocker,
        bystander: *bystander,
        p1,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::keywords;
    use crate::legality;
    use crate::mana;
    use crate::rules;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TOPAN_FREEBLADE;
    use crate::testing::TestResult;
    use crate::turns;
    use crate::zones;
    use vocabulary::logic::event::Event;
    use vocabulary::terms::ActivationLimit;
    use vocabulary::terms::PermanentActivation;
    use vocabulary::terms::Timing;
    use vocabulary::terms::Window;

    use super::ActivateConditionRow;
    use super::ConditionRow;
    use super::EventKind;
    use super::SnapshotA;
    use super::SnapshotAPrime;
    use super::SnapshotB;
    use super::SnapshotC;
    use super::SnapshotCombat;
    use super::datalog_derived;
    use super::sample;
    use super::snapshot_a;
    use super::snapshot_a_prime;
    use super::snapshot_b;
    use super::snapshot_c;
    use super::snapshot_combat;
    use super::translate_holds_unbound;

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

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_in_upkeep_snapshot() -> TestResult {
        let SnapshotAPrime { mut game, bears, wolf, p1, p2 } = snapshot_a_prime()?;
        let rows: Vec<ConditionRow> = vec![
            ("StepIs", rules::step_is(turns::Step::PrecombatMain), vec![(bears, p1.id, false), (wolf, p2.id, false)]),
            ("Any(main_phase)", rules::main_phase(), vec![(bears, p1.id, false), (wolf, p2.id, false)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, template, subjects) in &rows {
                let sampled = sample(template);
                assert_eq!(sampled.event, EventKind::Play, "{name}: the sample for this variant must be a Play condition");
                assert_eq!(sampled.known_gap, None, "{name}: this agree kind has no known gap");
                for (subject, holder, expected) in subjects {
                    let event = events::Play { card: *subject, player: *holder };
                    let rust = answers.eval(&sampled.condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Play>(answers, &event, p1.id, &sampled.condition) {
                        Ok(found) => found,
                        Err(error) => panic!("{name}: datalog translation failed: {error:?}"),
                    };
                    let datalog = derived.contains(&root.rel, &[Value::Entity(subject.to_bits()), Value::Entity(holder.to_bits())]);
                    assert_eq!(rust, datalog, "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?}");
                    assert_eq!(rust, *expected, "{name}: unexpected value for subject {subject:?} holder {holder:?}");
                }
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_with_bolt_on_the_stack() -> TestResult {
        let SnapshotB { mut game, bolt, bears, p1, p2 } = snapshot_b()?;
        let ever = rules::Condition::Happened(rules::EventPattern::Cast { caster: rules::Players::You }, Window::Ever);
        let this_turn = rules::Condition::Happened(rules::EventPattern::Cast { caster: rules::Players::You }, Window::ThisTurn);
        let rows: Vec<ConditionRow> = vec![
            ("StackEmpty", rules::stack_empty(), vec![(bolt, p1.id, false), (bears, p1.id, false), (bears, p2.id, false)]),
            ("HappenedEver", ever, vec![(bolt, p1.id, true), (bolt, p2.id, false), (bears, p1.id, true)]),
            ("HappenedThisTurn", this_turn, vec![(bolt, p1.id, true), (bolt, p2.id, false)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, condition, subjects) in &rows {
                let sampled = sample(condition);
                assert_eq!(sampled.event, EventKind::Play, "{name}: the sample for this variant must be a Play condition");
                assert_eq!(sampled.known_gap, None, "{name}: this agree kind has no known gap");
                for (subject, holder, expected) in subjects {
                    let event = events::Play { card: *subject, player: *holder };
                    let rust = answers.eval(condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Play>(answers, &event, p1.id, condition) {
                        Ok(found) => found,
                        Err(error) => panic!("{name}: datalog translation failed: {error:?}"),
                    };
                    let datalog = derived.contains(&root.rel, &[Value::Entity(subject.to_bits()), Value::Entity(holder.to_bits())]);
                    assert_eq!(rust, datalog, "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?}");
                    assert_eq!(rust, *expected, "{name}: unexpected value for subject {subject:?} holder {holder:?}");
                }
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_for_activate_kinds() -> TestResult {
        let SnapshotC { mut game, elves, ancestor, hateflayer, usher, hazard, bears, p1, p2 } = snapshot_c()?;
        let rows: Vec<ActivateConditionRow> = vec![
            ("ActivationIsManaAbility", rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY), vec![(elves, p1.id, 1, true), (ancestor, p1.id, 1, false), (bears, p1.id, 1, false)]),
            ("ActivationTiming", rules::Condition::ActivationTiming(events::Activate::ABILITY, Timing::Sorcery), vec![(ancestor, p1.id, 1, true), (elves, p1.id, 1, false), (bears, p1.id, 1, false)]),
            ("ActivationPermanentKind", rules::Condition::ActivationPermanentKind(events::Activate::ABILITY, PermanentActivation::Untap), vec![(hateflayer, p1.id, 1, true), (ancestor, p1.id, 1, false), (elves, p1.id, 1, false)]),
            ("ActivationLimitIsOnce", rules::Condition::ActivationLimitIs(events::Activate::ABILITY, ActivationLimit::Once), vec![(hazard, p1.id, 1, true), (usher, p1.id, 1, false), (elves, p1.id, 1, false)]),
            ("ActivationLimitIsOnceEachTurn", rules::Condition::ActivationLimitIs(events::Activate::ABILITY, ActivationLimit::OnceEachTurn), vec![(usher, p1.id, 1, true), (hazard, p1.id, 1, false), (elves, p1.id, 1, false)]),
            ("ActivationWasUsedThisTurn", rules::Condition::ActivationWasUsed(events::Activate::ABILITY, Window::ThisTurn), vec![(ancestor, p1.id, 1, true), (elves, p1.id, 1, false), (bears, p1.id, 1, false)]),
            ("ActivationWasUsedEver", rules::Condition::ActivationWasUsed(events::Activate::ABILITY, Window::Ever), vec![(ancestor, p1.id, 1, true), (elves, p1.id, 1, false)]),
            ("ControllerIs", rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PLAYER)), vec![(elves, p1.id, 1, true), (elves, p2.id, 1, false), (ancestor, p1.id, 1, true), (ancestor, p2.id, 1, false)]),
            ("ArgAmount", events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0)), vec![(elves, p1.id, 1, true), (elves, p1.id, 0, false), (ancestor, p1.id, 1, true)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, condition, subjects) in &rows {
                let sampled = sample(condition);
                assert_eq!(sampled.event, EventKind::Activate, "{name}: the sample for this variant must be an Activate condition");
                assert_eq!(sampled.known_gap, None, "{name}: this agree kind has no known gap");
                for (subject, holder, permanent_symbols, expected) in subjects {
                    let event = events::Activate { permanent: *subject, player: *holder, permanent_symbols: *permanent_symbols, ability: 0 };
                    let rust = answers.eval(condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Activate>(answers, &event, p1.id, condition) {
                        Ok(found) => found,
                        Err(error) => panic!("{name}: datalog translation failed: {error:?}"),
                    };
                    let datalog = derived.contains(&root.rel, &[Value::Entity(subject.to_bits()), Value::Entity(holder.to_bits())]);
                    assert_eq!(rust, datalog, "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?} permanent_symbols {permanent_symbols:?}");
                    assert_eq!(rust, *expected, "{name}: unexpected value for subject {subject:?} holder {holder:?} permanent_symbols {permanent_symbols:?}");
                }
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "disagreement: ControllerIs: rust=true datalog=false because the Activate candidate joins ACTIVATED_ABILITY (crates/rule-engine/mtds/datalog_legality/candidate_for.rs:59-66), which Grizzly Bears has none (crates/rule-engine/mtds/datalog_legality/activation_facts.rs:22-54), while Rust ControllerIs reads the subject controller directly (crates/rule-engine/mtds/rules/eval_activation_condition.rs:22-33)"]
    #[rustfmt::skip]
    fn controller_is_disagrees_on_bears_without_an_ability() -> TestResult {
        let SnapshotC { mut game, bears, p1, .. } = snapshot_c()?;
        let condition = rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PLAYER));
        let sampled = sample(&condition);
        assert_eq!(sampled.event, EventKind::Activate);
        game.read_rules(|answers, _legal| {
            let event = events::Activate { permanent: bears, player: p1.id, permanent_symbols: 1, ability: 0 };
            let rust = answers.eval(&condition, &event, Some(bears));
            let (derived, root) = match datalog_derived::<events::Activate>(answers, &event, p1.id, &condition) {
                Ok(found) => found,
                Err(error) => panic!("ControllerIs: datalog translation failed: {error:?}"),
            };
            let datalog = derived.contains(&root.rel, &[Value::Entity(bears.to_bits()), Value::Entity(p1.id.to_bits())]);
            assert_eq!(rust, datalog, "ControllerIs: Rust and Datalog disagree for bears holder {:?}", p1.id);
            assert!(rust, "ControllerIs: unexpected value for bears holder {:?}", p1.id);
        }).unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "disagreement: ArgAmount: rust=true datalog=false because the Activate candidate joins ACTIVATED_ABILITY (crates/rule-engine/mtds/datalog_legality/candidate_for.rs:59-66), which Grizzly Bears has none (crates/rule-engine/mtds/datalog_legality/activation_facts.rs:22-54), gating the EVENT_ARG read (crates/rule-engine/mtds/datalog_legality/translate_arg_amount.rs:36-46), while Rust ArgAmount reads the event amount alone (crates/rule-engine/mtds/rules/eval_count_condition.rs:19-23)"]
    #[rustfmt::skip]
    fn arg_amount_disagrees_on_bears_without_an_ability() -> TestResult {
        let SnapshotC { mut game, bears, p1, .. } = snapshot_c()?;
        let condition = events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0));
        let sampled = sample(&condition);
        assert_eq!(sampled.event, EventKind::Activate);
        game.read_rules(|answers, _legal| {
            let event = events::Activate { permanent: bears, player: p1.id, permanent_symbols: 1, ability: 0 };
            let rust = answers.eval(&condition, &event, Some(bears));
            let (derived, root) = match datalog_derived::<events::Activate>(answers, &event, p1.id, &condition) {
                Ok(found) => found,
                Err(error) => panic!("ArgAmount: datalog translation failed: {error:?}"),
            };
            let datalog = derived.contains(&root.rel, &[Value::Entity(bears.to_bits()), Value::Entity(p1.id.to_bits())]);
            assert_eq!(rust, datalog, "ArgAmount: Rust and Datalog disagree for bears holder {:?}", p1.id);
            assert!(rust, "ArgAmount: unexpected value for bears holder {:?}", p1.id);
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn known_gaps() -> TestResult {
        let templates: Vec<rules::Condition> = vec![
            rules::Condition::HasDesignation(vocabulary::RENOWNED),
            rules::Condition::Spell,
            rules::Condition::ControlledBy(rules::Players::You),
            rules::Condition::OwnedBy(rules::Players::You),
            rules::Condition::Enchanted,
            rules::Condition::Each(rules::Players::You, Box::new(rules::life().is(rules::Value(20).or_more()))),
            rules::Condition::AnyPlayer(rules::Players::All, Box::new(rules::life().is(rules::Value(20).or_more()))),
            rules::Condition::ArgCounter(rules::ArgId("kind"), vocabulary::TIME),
            rules::Condition::ArgAtLeastRemainingToughness(events::DealDamage::AMOUNT),
            rules::Condition::Count(events::DealDamage::AMOUNT, rules::Comparison::OrMore(1)),
            rules::Condition::CausedBy(crate::RESOLUTION_CAUSE),
            rules::Condition::EventIs(events::Attack::ID, rules::ArgRef::Arg(events::Attack::ATTACKER)),
            rules::Condition::Defines(vocabulary::ATTACK.named().unwrap()),
            rules::Condition::EachAssigned(Box::new(vocabulary::logic::Filter::permanent()), vocabulary::LETHAL_DAMAGE.named().unwrap()),
            rules::Condition::PaidAlternativeCost(vocabulary::terms::KeywordId("702.34a/flashback")),
        ];
        let sampled: Vec<super::Sample> = templates.iter().map(sample).collect();
        assert_eq!(sampled.len(), 15, "known_gaps: one template per gap variant");
        let mut names: Vec<&str> = sampled.iter().filter_map(|gap| gap.known_gap).collect();
        assert_eq!(names.len(), sampled.len(), "known_gaps: every template must sample to a known gap");
        names.sort_unstable();
        assert_eq!(names, ["AnyPlayer", "ArgAtLeastRemainingToughness", "ArgCounter", "CausedBy", "ControlledBy", "Count", "Defines", "Each", "EachAssigned", "Enchanted", "EventIs", "HasDesignation", "OwnedBy", "PaidAlternativeCost", "Spell"]);
        for gap in &sampled {
            let name = gap.known_gap.unwrap();
            let translated = match gap.event {
                EventKind::Play => translate_holds_unbound::<events::Play>(&gap.condition),
                EventKind::AbilityContext => translate_holds_unbound::<events::AbilityContext>(&gap.condition),
                EventKind::DealDamage => translate_holds_unbound::<events::DealDamage>(&gap.condition),
                EventKind::Attack => translate_holds_unbound::<events::Attack>(&gap.condition),
                EventKind::AssignCombatDamage => translate_holds_unbound::<events::AssignCombatDamage>(&gap.condition),
                other => panic!("{name}: a gap sample must name a special event kind, found {other:?}"),
            };
            assert!(matches!(translated, Err(legality::TranslationError::Untranslatable(_))), "{name}: the Datalog route must stay untranslatable while sample() marks it a gap, found {translated:?}");
        }
        let condition_for = |name: &str| sampled.iter().find(|gap| gap.known_gap == Some(name)).unwrap().condition.clone();
        let SnapshotA { mut game, bears, wolf, p1, p2, .. } = snapshot_a()?;
        game.read_rules(|answers, _legal| {
            let play_bears = events::Play { card: bears, player: p1.id };
            let play_wolf = events::Play { card: wolf, player: p1.id };
            assert!(!answers.eval(&condition_for("HasDesignation"), &play_bears, Some(bears)), "HasDesignation: Grizzly Bears are not renowned in snapshot A");
            assert!(!answers.eval(&condition_for("Spell"), &play_bears, Some(bears)), "Spell: a battlefield permanent is not a spell in snapshot A");
            assert!(!answers.eval(&condition_for("ControlledBy"), &play_bears, Some(bears)), "ControlledBy(You): YOU is the AbilityContext spell controller and does not resolve on a Play event");
            assert!(!answers.eval(&condition_for("ControlledBy"), &play_wolf, Some(wolf)), "ControlledBy(You): YOU is the AbilityContext spell controller and does not resolve on a Play event");
            assert!(!answers.eval(&condition_for("OwnedBy"), &play_bears, Some(bears)), "OwnedBy(You): YOU is the AbilityContext spell controller and does not resolve on a Play event");
            assert!(!answers.eval(&condition_for("OwnedBy"), &play_wolf, Some(wolf)), "OwnedBy(You): YOU is the AbilityContext spell controller and does not resolve on a Play event");
            assert!(!answers.eval(&condition_for("Enchanted"), &play_bears, Some(bears)), "Enchanted: no aura source resolves on a Play event in snapshot A");
            assert!(!answers.eval(&condition_for("PaidAlternativeCost"), &play_bears, Some(bears)), "PaidAlternativeCost: Grizzly Bears were not cast with flashback in snapshot A");
            let bears_context = events::AbilityContext { spell_or_ability: bears };
            let wolf_context = events::AbilityContext { spell_or_ability: wolf };
            assert!(answers.eval(&condition_for("Each"), &bears_context, Some(bears)), "Each(You): P1 has at least 20 life in snapshot A");
            assert!(!answers.eval(&condition_for("Each"), &wolf_context, Some(wolf)), "Each(You): P2 has less than 20 life in snapshot A");
            assert!(answers.eval(&condition_for("AnyPlayer"), &bears_context, Some(bears)), "AnyPlayer(All): some player has at least 20 life in snapshot A");
            let lethal = events::DealDamage { source: bears, recipient: wolf, amount: 3, cause: crate::RESOLUTION_CAUSE };
            assert!(!answers.eval(&condition_for("ArgCounter"), &lethal, Some(bears)), "ArgCounter: DealDamage carries no kind counter argument");
            assert!(answers.eval(&condition_for("ArgAtLeastRemainingToughness"), &lethal, Some(bears)), "ArgAtLeastRemainingToughness: 3 damage is at least Grizzly Bears remaining toughness 2");
            assert!(!answers.eval(&condition_for("ArgAtLeastRemainingToughness"), &events::DealDamage { amount: 1, ..lethal }, Some(bears)), "ArgAtLeastRemainingToughness: 1 damage is below Grizzly Bears remaining toughness 2");
            assert!(answers.eval(&condition_for("Count"), &lethal, Some(bears)), "Count: a DealDamage amount of 3 is at least 1");
            assert!(!answers.eval(&condition_for("Count"), &events::DealDamage { amount: 0, ..lethal }, Some(bears)), "Count: a DealDamage amount of 0 is not at least 1");
            assert!(answers.eval(&condition_for("CausedBy"), &lethal, Some(bears)), "CausedBy(RESOLUTION_CAUSE): this DealDamage was caused by resolution");
            assert!(!answers.eval(&condition_for("CausedBy"), &events::DealDamage { cause: events::AssignCombatDamage::ID, ..lethal }, Some(bears)), "CausedBy(RESOLUTION_CAUSE): this DealDamage was caused by combat damage assignment");
            let attack = events::Attack { attacker: bears, player: p2.id };
            assert!(answers.eval(&condition_for("EventIs"), &attack, Some(bears)), "EventIs(Attack, ATTACKER): Grizzly Bears are the attacker");
            assert!(!answers.eval(&condition_for("EventIs"), &attack, Some(wolf)), "EventIs(Attack, ATTACKER): Watchwolf is not the attacker");
            assert!(answers.eval(&condition_for("Defines"), &attack, Some(bears)), "Defines(ATTACK): Grizzly Bears attacking defines ATTACK");
            assert!(!answers.eval(&condition_for("Defines"), &attack, Some(*p1.id)), "Defines(ATTACK): P1 is not the attacking creature");
        }).unwrap();
        let SnapshotB { mut game, bolt, bears, p1, .. } = snapshot_b()?;
        game.read_rules(|answers, _legal| {
            assert!(answers.eval(&condition_for("Spell"), &events::Play { card: bolt, player: p1.id }, Some(bolt)), "Spell: Lightning Bolt on the stack is a spell");
            assert!(!answers.eval(&condition_for("Spell"), &events::Play { card: bears, player: p1.id }, Some(bears)), "Spell: Grizzly Bears on the battlefield is not a spell");
        }).unwrap();
        let SnapshotCombat { mut game, rats, blocker, .. } = snapshot_combat()?;
        game.read_rules(|answers, _legal| {
            let assignment = events::AssignCombatDamage { target: blocker, source: rats, amount: 1 };
            assert!(!answers.eval(&condition_for("EachAssigned"), &assignment, Some(blocker)), "EachAssigned: eval without a damage proposal is false in the combat snapshot");
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_on_zone_is_for_move_to_zone() -> TestResult {
        let SnapshotA { mut game, bears, p1, .. } = snapshot_a()?;
        let battlefield_zone = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let graveyard_zone = game.zone_entity(p1, GRAVEYARD).unwrap();
        let hand_zone = game.zone_entity(p1, HAND).unwrap();
        let sampled = sample(&rules::Condition::ZoneIs(zones::ZoneName::Battlefield));
        assert_eq!(sampled.event, EventKind::MoveToZone, "ZoneIs: the sample for this variant must be a MoveToZone condition");
        assert_eq!(sampled.known_gap, None, "ZoneIs: this agree kind has no known gap");
        let condition = sampled.condition;
        game.read_rules(|answers, _legal| {
            for (to, expected) in [(battlefield_zone, true), (graveyard_zone, false), (hand_zone, false)] {
                let event = events::MoveToZone { object: bears, to, from: Some(hand_zone), cause: crate::RESOLUTION_CAUSE, counters: vec![], is_entering_tapped: false, then: None };
                let rust = answers.eval(&condition, &event, Some(bears));
                let (derived, root) = match datalog_derived::<events::MoveToZone>(answers, &event, p1.id, &condition) {
                    Ok(found) => found,
                    Err(error) => panic!("ZoneIs: datalog translation failed: {error:?}"),
                };
                let datalog = derived.contains(&root.rel, &[Value::Entity(bears.to_bits()), Value::Entity(to.to_bits())]);
                assert_eq!(rust, datalog, "ZoneIs: Rust and Datalog disagree for destination {to:?}");
                assert_eq!(rust, expected, "ZoneIs: unexpected value for destination {to:?}");
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_on_blocking_for_assign_combat_damage() -> TestResult {
        let SnapshotCombat { mut game, rats, blocker, bystander, p1, .. } = snapshot_combat()?;
        let condition = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE).of(events::AssignCombatDamage::TARGET);
        game.read_rules(|answers, _legal| {
            for (target, expected) in [(blocker, true), (bystander, false)] {
                let event = events::AssignCombatDamage { target, source: rats, amount: 1 };
                let rust = answers.eval(&condition, &event, Some(target));
                let (derived, root) = match datalog_derived::<events::AssignCombatDamage>(answers, &event, p1.id, &condition) {
                    Ok(found) => found,
                    Err(error) => panic!("Blocking: datalog translation failed: {error:?}"),
                };
                let datalog = derived.contains(&root.rel, &[Value::Entity(target.to_bits()), Value::Entity(rats.to_bits())]);
                assert_eq!(rust, datalog, "Blocking: Rust and Datalog disagree for target {target:?}");
                assert_eq!(rust, expected, "Blocking: unexpected value for target {target:?}");
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn each_assigned_holds_when_every_permanent_takes_lethal_damage() -> TestResult {
        let SnapshotCombat { mut game, rats, blocker, bystander, .. } = snapshot_combat()?;
        let condition = sample(&rules::Condition::EachAssigned(Box::new(vocabulary::logic::Filter::permanent()), vocabulary::LETHAL_DAMAGE.named().unwrap())).condition;
        let event = events::AssignCombatDamage { target: blocker, source: rats, amount: 1 };
        game.read_rules(|answers, _legal| {
            let lethal = HashMap::from([(rats, 1), (blocker, 1), (bystander, 1)]);
            assert!(answers.eval_with_proposal(&condition, &event, Some(blocker), Some(&lethal), false), "EachAssigned: 1 damage from Typhoid Rats is lethal to every permanent here");
            let short = HashMap::from([(blocker, 1), (bystander, 1)]);
            assert!(!answers.eval_with_proposal(&condition, &event, Some(blocker), Some(&short), false), "EachAssigned: Typhoid Rats taking no proposed damage is not lethal");
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn paid_alternative_cost_holds_for_flashback_think_twice_on_the_stack() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]).graveyard([THINK_TWICE]).mana_pool(mana![2, U]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.play([p1.cast(think_twice)])?;
        let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        let condition = sample(&rules::Condition::PaidAlternativeCost(vocabulary::terms::KeywordId("702.34a/flashback"))).condition;
        game.read_rules(|answers, _legal| {
            let event = events::Play { card: *on_stack, player: p1.id };
            assert!(answers.eval(&condition, &event, Some(*on_stack)), "PaidAlternativeCost(flashback): Think Twice cast from the graveyard paid flashback");
            assert!(!answers.eval(&condition, &event, Some(*bears)), "PaidAlternativeCost(flashback): Grizzly Bears paid no alternative cost");
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn has_designation_holds_for_renowned_freeblade() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TOPAN_FREEBLADE, GRIZZLY_BEARS]), P2]);
        let [freeblade] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOPAN_FREEBLADE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.pass_to(turns::Step::DeclareAttackers), p2.pass_to(turns::Step::DeclareAttackers), p1.declare_attackers([freeblade])])?;
        game.play([p1.pass_to(turns::Step::CombatDamage), p2.pass_to(turns::Step::CombatDamage), p1.pass_priority(), p2.pass_priority()])?;
        let condition = sample(&rules::Condition::HasDesignation(vocabulary::RENOWNED)).condition;
        game.read_rules(|answers, _legal| {
            assert!(answers.eval(&condition, &events::Play { card: *freeblade, player: p1.id }, Some(*freeblade)), "HasDesignation(RENOWNED): Topan Freeblade became renowned");
            assert!(!answers.eval(&condition, &events::Play { card: *bears, player: p1.id }, Some(*bears)), "HasDesignation(RENOWNED): Grizzly Bears did not become renowned");
        }).unwrap();
        Ok(())
    }
}
