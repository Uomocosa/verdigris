use crate::logic;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Choice id for choosing which opponent copies the spell (CR 702.144a).
pub const CHOOSE_OPPONENT: terms::ChoiceId = terms::ChoiceId("702.144a/choose-opponent");

/// 707.10
///
/// To copy a spell, activated ability, or triggered ability means to put a copy of
/// it onto the stack; a copy of a spell isn’t cast and a copy of an activated ability isn’t
/// activated. A copy of a spell or ability copies both the characteristics of the spell or
/// ability and all decisions made for it, including modes, targets, the value of X, and
/// additional or alternative costs. (See rule 601, “Casting Spells.”) Choices that are
/// normally made on resolution are not copied. If an effect of the copy refers to objects
/// used to pay its costs, it uses the objects used to pay the costs of the original spell or
/// ability. A copy of a spell is owned by the player under whose control it was put on the
/// stack. A copy of a spell or ability is controlled by the player under whose control it was
/// put on the stack. A copy of a spell is itself a spell, even though it has no spell card
/// associated with it. A copy of an ability is itself an ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct CopySpell {
    #[arg]
    pub spell: Entity,
    /// The player under whose control the copies are put on the stack (707.10). Like
    /// `Cast::caster`, this names the player proposing the action, who becomes the copies’
    /// controller; it cannot be read from the spell, whose controller may differ.
    #[arg(would_be_controller)]
    pub player: terms::PlayerId,
    /// How many copies are put on the stack (“copy it for each …”, 702.40a/702.69a).
    #[arg]
    pub amount: u32,
    /// The keyword whose spell ability the copies leave out, as in 702.50a (“copy this spell
    /// except for its epic ability”).
    pub except: Option<terms::KeywordId>,
    #[arg]
    pub cause: terms::EventId,
}

impl logic::event::Event for CopySpell {
    const ID: terms::EventId = terms::EventId("707.10/copy-spell");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SPELL);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::CopySpell;

    #[test]
    fn copy_spell_args_are_bound() {
        let spell = Entity::PLACEHOLDER;
        let event = CopySpell {
            spell,
            player: terms::PlayerId(Entity::PLACEHOLDER),
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
            except: None,
        };
        assert_eq!(
            event.arg(CopySpell::SPELL),
            Some(crate::logic::ArgValue::Entity(spell))
        );
        assert_eq!(CopySpell::ID, terms::EventId("707.10/copy-spell"));
        assert_eq!(CopySpell::HOLDER, terms::ArgRef::Arg(CopySpell::SPELL));
        assert_eq!(
            CopySpell::args(),
            &[
                CopySpell::SPELL,
                CopySpell::PLAYER,
                CopySpell::AMOUNT,
                CopySpell::CAUSE
            ]
        );
    }
}
