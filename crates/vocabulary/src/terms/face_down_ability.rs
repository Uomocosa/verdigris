use atomic_delegate_macros::atomic_delegates;

use crate::cost;
use crate::keywords;
use crate::logic;
use crate::terms;

/// 702.37a
///
/// Morph is a static ability that functions in any zone from which you could play the card it’s
/// on, and the morph effect works any time the card is face down. “Morph [cost]” means “You may
/// cast this card as a 2/2 face-down creature with no text, no name, no subtypes, and no mana
/// cost by paying {3} rather than paying its mana cost.” (See rule 708, “Face-Down Spells and
/// Permanents.”)
///
/// # See also
///
/// 702.37c To cast a card using its morph ability, turn it face down and announce that you’re
/// using a morph ability. It becomes a 2/2 face-down creature card with no text, no name, no
/// subtypes, and no mana cost. Any effects or prohibitions that would apply to casting a card
/// with these characteristics (and not the face-up card’s characteristics) are applied to casting
/// this card. These values are the copiable values of that object’s characteristics. (See rule
/// 613, “Interaction of Continuous Effects,” and rule 707, “Copying Objects.”) Put it onto the
/// stack (as a face-down spell with the same characteristics), and pay {3} rather than pay its
/// mana cost. This follows the rules for paying alternative costs. You can use a morph ability to
/// cast a card from any zone from which you could normally cast it. When the spell resolves, it
/// enters the battlefield with the same characteristics the spell had. The morph effect applies to
/// the face-down object wherever it is, and it ends when the permanent is turned face up.
///
/// 708.2. Face-down spells and face-down permanents have no characteristics other than those
/// listed by the ability or rules that allowed the spell or permanent to be face down. Any listed
/// characteristics are the copiable values of that object’s characteristics. (See rule 613,
/// “Interaction of Continuous Effects,” and rule 707, “Copying Objects.”)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FaceDownAbility {
    /// The keyword granting this face-down form (702.37a morph, 702.168a disguise).
    pub id: terms::KeywordId,
    /// 702.37a: "by paying {3} rather than paying its mana cost" (702.168a says the same
    /// for disguise).
    pub cast_cost: logic::Cost,
    /// 702.37e: "show all players what the permanent’s morph cost would be if it were face up,
    /// pay that cost, then turn the permanent face up" (702.168d says the same for disguise).
    pub turn_up_cost: logic::Cost,
    /// The cause written on `events::TurnFaceUp` when this cost is paid to turn the permanent
    /// face up: the morph sub-rule's cause for morph, the disguise sub-rule's for disguise.
    pub turn_up_cause: terms::EventId,
    /// 708.2: the characteristics listed by the ability that allowed the object to be face down.
    pub listed: terms::FaceDownCharacteristics,
    /// 708.11: what is applied while the permanent is being turned face up when this ability's
    /// `turn_up_cost` is paid (702.37b megamorph's +1/+1 counter); empty for morph and disguise.
    /// Turned up another way, the cause differs and these do not apply.
    pub turned_up: Vec<terms::TurnedUpModification>,
}

impl FaceDownAbility {
    /// Morph: cast face down for {3}; `turn_up_cost` is the printed morph cost.
    #[must_use]
    pub fn morph(id: terms::KeywordId, turn_up_cost: logic::Cost) -> Self {
        Self {
            id,
            cast_cost: logic::Cost {
                generic: 3,
                ..logic::Cost::default()
            },
            turn_up_cost,
            turn_up_cause: terms::EventId("702.37e/turn-face-up"),
            listed: terms::FaceDownCharacteristics::default(),
            turned_up: Vec::new(),
        }
    }

    /// Disguise (702.168a): cast face down for {3} as a 2/2 face-down creature with ward {2}
    /// (702.168a: “cast this card as a 2/2 face-down creature with ward {2}”); `turn_up_cost`
    /// is the printed disguise cost, paid under 702.168d.
    #[must_use]
    pub fn disguise(id: terms::KeywordId, turn_up_cost: logic::Cost) -> Self {
        Self {
            turn_up_cause: terms::EventId("702.168d/turn-face-up"),
            listed: terms::FaceDownCharacteristics::default().keyword(keywords::ward(cost![2])),
            ..Self::morph(id, turn_up_cost)
        }
    }

    /// Megamorph (702.37b): morph, plus one +1/+1 counter when its megamorph cost is paid to
    /// turn it face up. A megamorph cost is a morph cost, so the turn-up is 702.37e's special
    /// action; the counter's cause is this ability's own, so “its megamorph cost was paid”
    /// (702.37b) is read from the `TurnFaceUp` cause, never from the keyword's name.
    #[must_use]
    pub fn megamorph(id: terms::KeywordId, turn_up_cost: logic::Cost) -> Self {
        Self {
            turn_up_cause: terms::EventId("702.37b/turn-face-up"),
            turned_up: vec![terms::TurnedUpModification::PutCounters(
                1 * crate::PLUS_ONE_PLUS_ONE,
            )],
            ..Self::morph(id, turn_up_cost)
        }
    }
}

#[atomic_delegates]
impl FaceDownAbility {
    /// The 708.2a definition this ability lists for a face-down spell or permanent: a 2/2
    /// face-down creature with no text, no name, no subtypes, and no mana cost, plus any
    /// characteristics the ability lists.
    #[must_use]
    pub fn face_down_definition(&self) -> logic::CardDefinition {}
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::FaceDownAbility;

    #[test]
    fn test_usage() {
        let ability = FaceDownAbility::morph(terms::KeywordId("702.37a/morph"), cost![2]);
        assert_eq!(ability.id, terms::KeywordId("702.37a/morph"));
        assert_eq!(ability.cast_cost, cost![3]);
        assert_eq!(ability.turn_up_cost, cost![2]);
        assert_eq!(
            ability.turn_up_cause,
            terms::EventId("702.37e/turn-face-up")
        );
        assert_eq!(
            ability.turned_up,
            Vec::new(),
            "702.37a: morph puts no counter"
        );
        let megamorph =
            FaceDownAbility::megamorph(terms::KeywordId("702.37b/megamorph"), cost![1, G]);
        assert_eq!(
            megamorph.turn_up_cause,
            terms::EventId("702.37b/turn-face-up"),
            "702.37b: its own cause says the megamorph cost was paid"
        );
        assert_eq!(
            megamorph.turned_up,
            vec![terms::TurnedUpModification::PutCounters(
                1 * crate::PLUS_ONE_PLUS_ONE
            )],
            "702.37b: put a +1/+1 counter on it if its megamorph cost was paid"
        );
        assert_eq!(
            megamorph.cast_cost,
            cost![3],
            "702.37b: cast face down for {{3}}"
        );
        let disguise =
            FaceDownAbility::disguise(terms::KeywordId("702.168a/disguise"), cost![1, G]);
        assert_eq!(disguise.id, terms::KeywordId("702.168a/disguise"));
        assert_eq!(
            disguise.cast_cost,
            cost![3],
            "702.168a: cast face down for {{3}}"
        );
        assert_eq!(disguise.turn_up_cost, cost![1, G]);
        assert_eq!(
            disguise.turn_up_cause,
            terms::EventId("702.168d/turn-face-up")
        );
        assert_eq!(
            disguise.listed.keywords,
            vec![keywords::ward(cost![2])],
            "702.168a: a 2/2 face-down creature with ward {{2}}"
        );
        assert_eq!(
            disguise.turned_up,
            Vec::new(),
            "702.168a: disguise puts no counter"
        );
        let face_down = ability.face_down_definition();
        assert!(face_down.name.is_empty(), "702.37a: no name");
        assert_eq!(
            face_down.cost,
            logic::Cost::default(),
            "702.37a: no mana cost"
        );
        assert_eq!(face_down.type_line.types, vec![terms::CardType::Creature]);
        assert!(
            face_down.type_line.subtypes.is_empty(),
            "702.37a: no subtypes"
        );
        assert_eq!(
            face_down.power_toughness,
            Some(terms::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
        assert!(face_down.text.is_empty(), "702.37a: no text");
        assert!(
            face_down.stated_colors.is_empty(),
            "702.37a: no colour listed"
        );
    }
}
