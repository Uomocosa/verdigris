use crate::datalog;
use crate::logic;
use crate::terms;

pub const CANDIDATE: frogmyr::Rel = frogmyr::Rel("candidate");
pub const VIOLATES: frogmyr::Rel = frogmyr::Rel("violates");
pub const WAIVED: frogmyr::Rel = frogmyr::Rel("waived");
pub const HAS: frogmyr::Rel = frogmyr::Rel("has");
pub const HAS_KEYWORD: frogmyr::Rel = frogmyr::Rel("has_keyword");
pub const HAS_DESIGNATION: frogmyr::Rel = frogmyr::Rel("has_designation");
pub const NAME: frogmyr::Rel = frogmyr::Rel("name");
pub const EVENT_ARG: frogmyr::Rel = frogmyr::Rel("event_arg");
pub const X_VAR: &str = "X";
pub const Y_VAR: &str = "Y";
pub const HOLDS_PREFIX: &str = "holds_";

pub const CARD_TYPE: frogmyr::Rel = frogmyr::Rel("card_type");
pub const COLOR: frogmyr::Rel = frogmyr::Rel("color");
pub const SUBTYPE: frogmyr::Rel = frogmyr::Rel("subtype");
pub const SUPERTYPE: frogmyr::Rel = frogmyr::Rel("supertype");
pub const IN_ZONE: frogmyr::Rel = frogmyr::Rel("in_zone");
pub const CAST_FROM: frogmyr::Rel = frogmyr::Rel("cast_from");
pub const OWNER: frogmyr::Rel = frogmyr::Rel("owner");
pub const BLOCKING: frogmyr::Rel = frogmyr::Rel("blocking");
pub const PRIORITY: frogmyr::Rel = frogmyr::Rel("priority");
pub const ACTIVE: frogmyr::Rel = frogmyr::Rel("active");
pub const STEP: frogmyr::Rel = frogmyr::Rel("step");
pub const MAIN_STEP: frogmyr::Rel = frogmyr::Rel("main_step");
pub const STACK_EMPTY: frogmyr::Rel = frogmyr::Rel("stack_empty");
pub const LAND_PLAY_AVAILABLE: frogmyr::Rel = frogmyr::Rel("land_play_available");
pub const CONTROLLER: frogmyr::Rel = frogmyr::Rel("controller");
pub const ATTACKING_PLAYER: frogmyr::Rel = frogmyr::Rel("attacking_player");
pub const YOU_CONTROL: frogmyr::Rel = frogmyr::Rel("you_control");

/// The states a `has::<C>()` condition translates to Datalog.
///
/// Written once from the components' own ids: the engine fills the `has`
/// facts from this same list, so the text cannot drift apart.
pub const DATALOG_STATES: &[terms::ComponentId] = &[
    <terms::Creature as logic::ComponentIdentity>::ID,
    <terms::OnBattlefield as logic::ComponentIdentity>::ID,
    <terms::Tapped as logic::ComponentIdentity>::ID,
    <terms::SummoningSick as logic::ComponentIdentity>::ID,
    <terms::Token as logic::ComponentIdentity>::ID,
    <terms::Commander as logic::ComponentIdentity>::ID,
    <terms::Attacking as logic::ComponentIdentity>::ID,
    <terms::Blocked as logic::ComponentIdentity>::ID,
    <terms::PhasedOut as logic::ComponentIdentity>::ID,
    <terms::ChosenToAttack as logic::ComponentIdentity>::ID,
];

pub const LAND: &str = datalog::Symbols::card_type(terms::CardType::Land);
pub const INSTANT: &str = datalog::Symbols::card_type(terms::CardType::Instant);
pub const HAND: &str = datalog::Symbols::zone(terms::ZoneName::Hand);
pub const COMMAND: &str = datalog::Symbols::zone(terms::ZoneName::Command);
pub const PRECOMBAT_MAIN: &str = datalog::Symbols::step(logic::Step::PrecombatMain);
pub const POSTCOMBAT_MAIN: &str = datalog::Symbols::step(logic::Step::PostcombatMain);
