use crate::logic;
use crate::terms;

pub fn creature(
    name: impl Into<terms::CardName>,
    cost: logic::Mana,
    power_toughness: terms::PowerToughness,
) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost,
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Creature],
            subtypes: Vec::new(),
        },
        power_toughness: Some(power_toughness),
        loyalty: None,
        lit_up: Vec::new(),
        text: Vec::new(),
        added_keywords: Vec::new(),
    })
}

#[must_use]
pub fn token(colors: impl IntoIterator<Item = terms::Color>) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: terms::CardName::from(String::new()),
        cost: logic::Mana::default(),
        stated_colors: colors.into_iter().collect(),
        type_line: logic::TypeLine::default(),
        power_toughness: None,
        loyalty: None,
        lit_up: Vec::new(),
        text: Vec::new(),
        added_keywords: Vec::new(),
    })
}

pub fn artifact_creature(
    name: impl Into<terms::CardName>,
    cost: logic::Mana,
    power_toughness: terms::PowerToughness,
) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost,
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Artifact, terms::CardType::Creature],
            subtypes: Vec::new(),
        },
        power_toughness: Some(power_toughness),
        loyalty: None,
        lit_up: Vec::new(),
        text: Vec::new(),
        added_keywords: Vec::new(),
    })
}

pub fn planeswalker(
    name: impl Into<terms::CardName>,
    cost: logic::Mana,
    loyalty: u32,
) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost,
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Planeswalker],
            subtypes: Vec::new(),
        },
        power_toughness: None,
        loyalty: Some(loyalty),
        lit_up: Vec::new(),
        text: vec![logic::Ability::from(
            crate::card_text::statics::enters_with(
                crate::terms::Amount::from(loyalty) * crate::LOYALTY,
            ),
        )],
        added_keywords: Vec::new(),
    })
}

pub fn instant(name: impl Into<terms::CardName>, cost: logic::Mana) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost,
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Instant],
            subtypes: Vec::new(),
        },
        power_toughness: None,
        loyalty: None,
        lit_up: Vec::new(),
        text: Vec::new(),
        added_keywords: Vec::new(),
    })
}

pub fn conspiracy(name: impl Into<terms::CardName>) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost: logic::Mana::default(),
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Conspiracy],
            subtypes: Vec::new(),
        },
        power_toughness: None,
        loyalty: None,
        lit_up: Vec::new(),
        text: Vec::new(),
        added_keywords: Vec::new(),
    })
}

pub fn sorcery(name: impl Into<terms::CardName>, cost: logic::Mana) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost,
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Sorcery],
            subtypes: Vec::new(),
        },
        power_toughness: None,
        loyalty: None,
        lit_up: Vec::new(),
        text: Vec::new(),
        added_keywords: Vec::new(),
    })
}

#[must_use]
pub fn double_faced(
    kind: logic::DoubleFacedKind,
    front: logic::CardDefinition,
    back: logic::CardDefinition,
) -> logic::CardDefinition {
    match (front, back) {
        (logic::CardDefinition::Single(front_face), logic::CardDefinition::Single(back_face)) => {
            logic::CardDefinition::DoubleFaced {
                kind,
                front: Box::new(front_face),
                back: Box::new(back_face),
                up: terms::Face::Front,
            }
        }
        (front_face_up, _) => front_face_up,
    }
}

#[must_use]
pub fn split(left: logic::CardDefinition, right: logic::CardDefinition) -> logic::CardDefinition {
    split_with_shared_type_line(left, right, None)
}

#[must_use]
pub fn split_with_shared_type_line(
    left: logic::CardDefinition,
    right: logic::CardDefinition,
    shared_type_line: Option<logic::TypeLine>,
) -> logic::CardDefinition {
    match (left, right) {
        (logic::CardDefinition::Single(left_face), logic::CardDefinition::Single(right_face)) => {
            logic::CardDefinition::Split {
                left: Box::new(left_face),
                right: Box::new(right_face),
                shared_type_line,
            }
        }
        (left_half_up, _) => left_half_up,
    }
}

pub fn land(
    name: impl Into<terms::CardName>,
    land_subtypes: impl IntoIterator<Item = logic::LandType>,
) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost: logic::Mana::default(),
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Land],
            subtypes: land_subtypes.into_iter().map(logic::LandType::subtype).collect(),
        },
        power_toughness: None,
        loyalty: None,
        lit_up: Vec::new(),
        text: Vec::new(),
        added_keywords: Vec::new(),
    })
}
