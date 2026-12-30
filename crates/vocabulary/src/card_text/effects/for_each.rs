use crate::logic;
use crate::terms;

pub enum ForEachSubjects {
    Players(logic::Players),
    Objects(logic::Filter),
}

impl From<logic::Players> for ForEachSubjects {
    fn from(players: logic::Players) -> Self {
        Self::Players(players)
    }
}

impl From<logic::PlayersGroup> for ForEachSubjects {
    fn from(group: logic::PlayersGroup) -> Self {
        Self::Players(*group)
    }
}

impl From<logic::Filter> for ForEachSubjects {
    fn from(filter: logic::Filter) -> Self {
        Self::Objects(filter)
    }
}

impl From<logic::ObjectsGroup> for ForEachSubjects {
    fn from(group: logic::ObjectsGroup) -> Self {
        Self::Objects((*group).clone())
    }
}

#[must_use]
pub fn for_each<R: Into<logic::Effect>>(
    subjects: impl Into<ForEachSubjects>,
    effect: impl FnOnce(terms::ArgRef) -> R,
) -> logic::Effect {
    let kind = match subjects.into() {
        ForEachSubjects::Players(players) => terms::EffectKind::ForEachPlayers {
            players,
            effect: Box::new(effect(terms::ArgRef::EachPlayer).into()),
        },
        ForEachSubjects::Objects(filter) => terms::EffectKind::ForEachObjects {
            filter,
            effect: Box::new(effect(terms::ArgRef::EachObject).into()),
        },
    };
    logic::Effect {
        kind,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
