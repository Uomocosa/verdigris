use crate::prelude::*;

/// 601.2i
///
/// Once the steps described in 601.2a–h are completed, effects that modify the
/// characteristics of the spell as it’s cast are applied, then the spell becomes cast. Any
/// abilities that trigger when a spell is cast or put onto the stack trigger at this time.
pub const CAST: logic::Definition<events::Cast> = logic::Definition::new(ID, default);

/// The spell being cast (601.2a: “cast that card as a spell”): the subject a casting
/// permission asks about, as in “if the resulting spell is an instant or sorcery spell”
/// (702.34a).
#[must_use]
pub const fn spell_being_cast() -> terms::ArgRef {
    terms::ArgRef::Arg(events::Cast::SPELL)
}

/// The caster of the spell being cast (601.2a).
#[must_use]
pub const fn caster() -> terms::ArgId {
    events::Cast::CASTER
}

const ID: terms::DefinitionId = terms::DefinitionId("601.2i/cast");

const fn default() -> logic::Definition {
    logic::Definition::event_by::<events::Cast>(events::Cast::SPELL)
}
