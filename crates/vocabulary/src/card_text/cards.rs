use crate::logic;
use crate::terms;

pub fn creature(
    name: impl Into<terms::CardName>,
    cost: logic::Cost,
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
        text: Vec::new(),
    })
}

#[must_use]
pub fn token(colors: impl IntoIterator<Item = terms::Color>) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: terms::CardName::from(String::new()),
        cost: logic::Cost::default(),
        stated_colors: colors.into_iter().collect(),
        type_line: logic::TypeLine::default(),
        power_toughness: None,
        text: Vec::new(),
    })
}

pub fn artifact_creature(
    name: impl Into<terms::CardName>,
    cost: logic::Cost,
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
        text: Vec::new(),
    })
}

pub fn instant(name: impl Into<terms::CardName>, cost: logic::Cost) -> logic::CardDefinition {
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
        text: Vec::new(),
    })
}

pub fn sorcery(name: impl Into<terms::CardName>, cost: logic::Cost) -> logic::CardDefinition {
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
        text: Vec::new(),
    })
}

pub fn land(
    name: impl Into<terms::CardName>,
    land_subtypes: impl IntoIterator<Item = logic::LandType>,
) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: name.into(),
        cost: logic::Cost::default(),
        stated_colors: Vec::new(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: vec![terms::CardType::Land],
            subtypes: land_subtypes.into_iter().map(logic::LandType::subtype).collect(),
        },
        power_toughness: None,
        text: Vec::new(),
    })
}
