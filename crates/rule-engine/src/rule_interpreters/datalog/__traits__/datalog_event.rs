use magic_vocabulary::logic::hook_event::HookEvent;

use crate::datalog;
use crate::events;
use crate::rules;

pub trait DatalogEvent: magic_vocabulary::logic::event::Event {
    const X: datalog::Column;
    const Y: datalog::Column;
    const ABILITY: Option<datalog::Column> = None;
    #[must_use]
    fn extra_rules() -> Vec<frogmyr::Rule> {
        Vec::new()
    }
}

impl DatalogEvent for events::AbilityContext {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SPELL_OR_ABILITY));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::SPELL_OR_ABILITY));
}

impl DatalogEvent for events::Activate {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const ABILITY: Option<datalog::Column> = Some(datalog::Column::ability_of(rules::ArgRef::Arg(
        Self::ABILITY,
    )));
}

impl DatalogEvent for events::AddPhase {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl DatalogEvent for events::AddTurn {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::AssignCombatDamage {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TARGET));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SOURCE));
}

impl DatalogEvent for events::Attach {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::OBJECT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TARGET));
}

impl DatalogEvent for events::Attack {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::ATTACKER));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::ATTACKER));
}

impl DatalogEvent for events::BecomeBlocked {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CREATURE));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::BecomeBlocking {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CREATURE));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::BecomeColor {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TARGET));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::LinkObjects {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::OBJECT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TO));
}

impl DatalogEvent for events::Pair {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::OBJECT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PARTNER));
}

impl DatalogEvent for events::BecomeDesignation {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::OBJECT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::BecomeTarget {
    const X: datalog::Column = datalog::Column::object_or_player(rules::ArgRef::Arg(Self::TARGET));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TARGETED_BY));
}

impl DatalogEvent for events::BecomeUnblocked {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CREATURE));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::BeginTheGameOnTheBattlefield {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CARD));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::CARD));
}

impl DatalogEvent for events::Cast {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SPELL));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::CASTER));
}

impl DatalogEvent for events::Counter {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SPELL));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Create {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TOKEN));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::TOKEN));
}

impl DatalogEvent for events::DealDamage {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SOURCE));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::RECIPIENT));
}

impl DatalogEvent for events::DeclareAttackers {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::ATTACKERS));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::ATTACKERS));
}

impl DatalogEvent for events::DeclareBlocker {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::BLOCKER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::ATTACKER));
}

impl DatalogEvent for events::DeclareBlockers {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::BLOCKERS));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::BLOCKERS));
}

impl DatalogEvent for events::Destroy {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Discard {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CARDS));
    const Y: datalog::Column = datalog::Column::player(Self::CARDS.owner());
}

impl DatalogEvent for events::Draw {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::AMOUNT));
}

impl DatalogEvent for events::DrawFromEmptyLibrary {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl DatalogEvent for events::GainControl {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::OBJECT));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl DatalogEvent for events::GainKeyword {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TARGET));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::ApplyModification {
    const X: datalog::Column = datalog::Column::object_or_player(rules::ArgRef::Arg(Self::TARGET));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::GainLife {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::AMOUNT));
}

impl DatalogEvent for events::JoinCombatDamageStep {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CREATURE));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::CREATURE));
}

impl DatalogEvent for events::LoseGame {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl DatalogEvent for events::LoseLife {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::AMOUNT));
}

impl DatalogEvent for events::IncreaseSpeed {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::AMOUNT));
}

impl DatalogEvent for events::LoseUnspentMana {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl DatalogEvent for events::Mill {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::AMOUNT));
}

impl DatalogEvent for events::ModifyPowerToughness {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::TARGET));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::MoveToZone {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::OBJECT));
    const Y: datalog::Column = datalog::Column::zone(rules::ArgRef::Arg(Self::TO));
}

impl DatalogEvent for events::Play {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CARD));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl DatalogEvent for events::PutCounters {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::RECIPIENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::AMOUNT));
}

impl DatalogEvent for events::Regenerate {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::RegenerationApplied {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::RemoveCounters {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::RECIPIENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::KIND));
}

impl DatalogEvent for events::ExileFromTop {
    const X: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SOURCE));
}

impl DatalogEvent for events::CastDuringResolution {
    const X: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CARD));
}

impl DatalogEvent for events::LookAtTop {
    const X: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SOURCE));
}

impl DatalogEvent for events::PutInLibrary {
    const X: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SOURCE));
}

impl DatalogEvent for events::Reveal {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CARDS));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl DatalogEvent for events::RevealTop {
    const X: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::SOURCE));
}

impl DatalogEvent for events::RemoveDamage {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Sacrifice {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Shuffle {
    const X: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Search {
    const X: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::SetLifeTotal {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Transform {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Convert {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Tap {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::Untap {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PERMANENT));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CAUSE));
}

impl DatalogEvent for events::WinGame {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
    const Y: datalog::Column = datalog::Column::player(rules::ArgRef::Arg(Self::PLAYER));
}

impl<E: HookEvent> DatalogEvent for rules::Hooked<E> {
    const X: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::CARD));
    const Y: datalog::Column = datalog::Column::object(rules::ArgRef::Arg(Self::PLAYER));
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::events;
    use crate::rules;
    use magic_vocabulary::logic::EventArgs;

    #[test]
    fn test_usage() {
        assert_eq!(
            events::Play::X,
            datalog::Column::object(rules::ArgRef::Arg(events::Play::CARD))
        );
        assert_eq!(
            events::Play::Y,
            datalog::Column::player(rules::ArgRef::Arg(events::Play::PLAYER))
        );
        assert_eq!(events::Play::ABILITY, None);
        assert_eq!(
            events::Attack::Y,
            datalog::Column::player(rules::ArgRef::Arg(events::Attack::ATTACKER)),
            "Attack's Y is its ATTACKER argument read as a player, as candidate_for did before"
        );
        assert_eq!(
            events::BecomeTarget::X,
            datalog::Column::object_or_player(rules::ArgRef::Arg(events::BecomeTarget::TARGET)),
            "601.2c The player announces their choice of an appropriate object or player for each target the spell requires. A spell may require some targets only if an alternative or additional cost (such as a kicker cost) or a particular mode was chosen for it; otherwise, the spell is cast as though it did not require those targets. Similarly, a spell may require alternative targets only if an alternative or additional cost was chosen for it. If the spell has a variable number of targets, the player announces how many targets they will choose before they announce those targets. In some cases, the number of targets will be defined by the spell’s text. Once the number of targets the spell has is determined, that number doesn’t change, even if the information used to determine the number of targets does. The same target can’t be chosen multiple times for any one instance of the word “target” on the spell. However, if the spell uses the word “target” in multiple places, the same object or player can be chosen once for each instance of the word “target” (as long as it fits the targeting criteria). If any effects say that an object or player must be chosen as a target, the player chooses targets so that they obey the maximum possible number of such effects without violating any rules or effects that say that an object or player can’t be chosen as a target. The chosen objects and/or players each become a target of that spell. (Any abilities that trigger when those objects and/or players become the target of a spell trigger at this point; they’ll wait to be put on the stack until the spell has finished being cast.) 115.1 Some spells and abilities require their controller to choose one or more targets for them. The targets are object(s) and/or player(s) the spell or ability will affect."
        );
        assert_eq!(
            events::BecomeTarget::X.kind,
            datalog::ColumnKind::ObjectOrPlayer,
            "115.1: BecomeTarget's TARGET column is the object-or-player column"
        );
        assert_eq!(
            events::BecomeTarget::kinds()[0],
            rules::ArgKind::ObjectOrPlayer,
            "115.1: BecomeTarget's TARGET field kind is ObjectOrPlayer, matching its column"
        );
        assert_eq!(
            <events::Activate as DatalogEvent>::ABILITY,
            Some(datalog::Column::ability_of(rules::ArgRef::Arg(
                events::Activate::ABILITY
            )))
        );
        assert_eq!(
            events::MoveToZone::Y,
            datalog::Column::zone(rules::ArgRef::Arg(events::MoveToZone::TO))
        );
        assert_eq!(
            events::Discard::X,
            datalog::Column::object(rules::ArgRef::Arg(events::Discard::CARDS))
        );
        assert_eq!(
            events::Discard::Y,
            datalog::Column::player(events::Discard::CARDS.owner()),
            "701.9a To discard a card, move it from its owner's hand to that player's graveyard"
        );
        assert_eq!(
            <rules::Hooked<events::OpeningHandAction> as DatalogEvent>::X,
            datalog::Column::object(rules::ArgRef::Arg(
                rules::Hooked::<events::OpeningHandAction>::CARD
            ))
        );
        assert_eq!(
            <rules::Hooked<events::OpeningHandAction> as DatalogEvent>::Y,
            datalog::Column::object(rules::ArgRef::Arg(
                rules::Hooked::<events::OpeningHandAction>::PLAYER
            ))
        );
        assert_eq!(events::Play::extra_rules(), Vec::<frogmyr::Rule>::new());
    }
}
