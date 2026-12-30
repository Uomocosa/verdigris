use crate::logic;
use bevy::prelude::Component;

use crate::terms;

/// 110.5.
///
/// A permanent’s status is its physical state. There are four status categories, each of which has
/// two possible values: tapped/untapped, flipped/unflipped, face up/face down, and phased in/phased
/// out. Each permanent always has one of these values for each of these categories.
///
/// # See also
///
/// 708.2. Face-down spells and face-down permanents have no characteristics other than those listed
/// by the ability or rules that allowed the spell or permanent to be face down. Any listed
/// characteristics are the copiable values of that object’s characteristics. (See rule 613,
/// “Interaction of Continuous Effects,” and rule 707, “Copying Objects.”)
///
/// 708.2a If a face-up permanent is turned face down by a spell or ability that doesn’t list any
/// characteristics for that object, it becomes a 2/2 face-down creature with no text, no name, no
/// subtypes, and no mana cost. A permanent that enters the battlefield face down also has these
/// characteristics unless otherwise specified by the effect that put it onto the battlefield face
/// down or allowed it to be cast face down. These values are the copiable values of that object’s
/// characteristics.
///
/// 613.2b Layer 1b: Face-down spells and permanents have their characteristics modified as defined
/// in rule 708.2.
///
/// # Notes
///
/// 110.5b ("Permanents enter the battlefield untapped, unflipped, face up, and phased in unless a
/// spell or ability says otherwise.") and 110.5d ("Only permanents have status. Cards not on the
/// battlefield do not.") are not modelled here: the zone move performs the status instead — a
/// face-down permanent that leaves the battlefield becomes a new object (400.7) and carries no
/// `FaceDown`, while a face-down spell entering from the stack keeps it (708.4).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct FaceDown {
    /// 708.2: the characteristics the ability or rules that allowed this object to be face down
    /// list. The default is 708.2a: a 2/2 face-down creature with no text, no name, no subtypes,
    /// and no mana cost.
    pub listed: terms::FaceDownCharacteristics,
}

impl logic::ComponentIdentity for FaceDown {
    const ID: terms::ComponentId = terms::ComponentId("face_down");
}

impl FaceDown {
    #[must_use]
    pub const fn new(listed: terms::FaceDownCharacteristics) -> Self {
        Self { listed }
    }
}

#[cfg(test)]
mod tests {
    use crate::CYBERMAN;
    use crate::cost;
    use crate::keywords;
    use crate::pt;
    use crate::terms;

    use super::FaceDown;

    #[test]
    fn test_usage() {
        let listed = terms::FaceDownCharacteristics::default()
            .artifact()
            .subtype(CYBERMAN)
            .keyword(keywords::ward(cost![2]))
            .pt(pt!(2, 2));
        let face_down = FaceDown::new(listed.clone());
        assert_eq!(face_down.listed, listed);
        assert_eq!(FaceDown::default().listed.listed_pt(), pt!(2, 2));
    }
}
