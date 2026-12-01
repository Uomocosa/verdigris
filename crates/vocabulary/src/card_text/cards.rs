use crate::logic;
use crate::terms;

pub fn creature(
    name: impl Into<terms::CardName>,
    cost: logic::Cost,
    power_toughness: terms::PowerToughness,
) -> terms::CardDefinition {
    terms::CardDefinition {
        name: name.into(),
        cost,
        type_line: terms::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Creature],
            subtypes: Vec::new(),
        },
        power_toughness: Some(power_toughness),
        text: Vec::new(),
    }
}

pub fn artifact_creature(
    name: impl Into<terms::CardName>,
    cost: logic::Cost,
    power_toughness: terms::PowerToughness,
) -> terms::CardDefinition {
    terms::CardDefinition {
        name: name.into(),
        cost,
        type_line: terms::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Artifact, terms::CardType::Creature],
            subtypes: Vec::new(),
        },
        power_toughness: Some(power_toughness),
        text: Vec::new(),
    }
}

pub fn instant(name: impl Into<terms::CardName>, cost: logic::Cost) -> terms::CardDefinition {
    terms::CardDefinition {
        name: name.into(),
        cost,
        type_line: terms::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Instant],
            subtypes: Vec::new(),
        },
        power_toughness: None,
        text: Vec::new(),
    }
}

pub fn sorcery(name: impl Into<terms::CardName>, cost: logic::Cost) -> terms::CardDefinition {
    terms::CardDefinition {
        name: name.into(),
        cost,
        type_line: terms::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Sorcery],
            subtypes: Vec::new(),
        },
        power_toughness: None,
        text: Vec::new(),
    }
}

pub fn land(
    name: impl Into<terms::CardName>,
    land_subtypes: impl IntoIterator<Item = logic::LandType>,
) -> terms::CardDefinition {
    terms::CardDefinition {
        name: name.into(),
        cost: logic::Cost::default(),
        type_line: terms::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Land],
            subtypes: land_subtypes.into_iter().map(logic::LandType::subtype).collect(),
        },
        power_toughness: None,
        text: Vec::new(),
    }
}
