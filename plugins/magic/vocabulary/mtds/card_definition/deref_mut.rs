use crate::logic;
use crate::terms;

pub fn deref_mut(definition: &mut logic::CardDefinition) -> &mut logic::CardFace {
    match definition {
        logic::CardDefinition::Single(face) => face,
        logic::CardDefinition::DoubleFaced {
            front, back, up, ..
        } => match up {
            terms::Face::Front => front,
            terms::Face::Back => back,
        },
        logic::CardDefinition::Split { left, .. } => left,
    }
}

// no test_usage necessary
