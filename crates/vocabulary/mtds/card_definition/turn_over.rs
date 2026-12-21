use crate::logic;
use crate::terms;

pub fn turn_over(definition: &mut logic::CardDefinition) -> bool {
    let logic::CardDefinition::DoubleFaced {
        kind,
        front,
        back,
        up,
    } = definition
    else {
        return false;
    };
    if *kind == logic::DoubleFacedKind::Meld {
        return false;
    }
    let other = match up {
        terms::Face::Front => back,
        terms::Face::Back => front,
    };
    if other.type_line.types.iter().any(|card_type| {
        matches!(
            card_type,
            terms::CardType::Instant | terms::CardType::Sorcery
        )
    }) {
        return false;
    }
    *up = match up {
        terms::Face::Front => terms::Face::Back,
        terms::Face::Back => terms::Face::Front,
    };
    true
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use super::turn_over;

    #[test]
    fn test_usage() {
        let face = |name: &str| {
            cards::creature(
                name,
                logic::Cost::default(),
                terms::PowerToughness {
                    power: 0,
                    toughness: 3,
                },
            )
        };
        let mut ludevic = cards::double_faced(
            logic::DoubleFacedKind::Nonmodal,
            face("Ludevic's Test Subject"),
            face("Ludevic's Abomination"),
        );
        assert!(turn_over(&mut ludevic), "701.27a: the other face turns up");
        assert_eq!(ludevic.up(), terms::Face::Back);
        assert!(turn_over(&mut ludevic), "701.27a: and back again");
        assert!(ludevic.is_front_face_up());
        let mut meld = cards::double_faced(logic::DoubleFacedKind::Meld, face("A"), face("B"));
        assert!(!turn_over(&mut meld), "712.4c: meld cannot turn");
        let mut single = face("Grizzly Bears");
        assert!(!turn_over(&mut single), "712.9: one face cannot turn");
        let mut sorcery_back = cards::double_faced(
            logic::DoubleFacedKind::Nonmodal,
            face("Front"),
            cards::sorcery("Back", logic::Cost::default()),
        );
        assert!(
            !turn_over(&mut sorcery_back),
            "701.27d/712.10: an instant or sorcery face stops the turn"
        );
    }
}
