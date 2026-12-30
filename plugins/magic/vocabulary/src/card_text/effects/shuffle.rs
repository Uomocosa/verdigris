use crate::card_text;
use crate::logic;
use crate::terms;

pub trait ShuffleArg {
    type Output;

    fn into_shuffle(self) -> Self::Output;
}

impl ShuffleArg for terms::Library {
    type Output = logic::Effect;

    fn into_shuffle(self) -> Self::Output {
        let zone: terms::Zone = self.into();
        zone.into_shuffle()
    }
}

impl ShuffleArg for terms::Zone {
    type Output = logic::Effect;

    fn into_shuffle(self) -> Self::Output {
        logic::Effect {
            kind: terms::EffectKind::Shuffle { zone: self },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ShuffleInto {
    pub object: logic::PutObject,
}

impl ShuffleInto {
    #[must_use]
    pub fn into(self, library: terms::Library) -> logic::Effect {
        let zone: terms::Zone = library.into();
        match self.object {
            logic::PutObject::Target(found) => logic::Effect {
                kind: terms::EffectKind::ShuffleObjects { zone },
                follow_ups: [None, None, None, None],
                then: None,
                duration: terms::Duration::Instant,
                target: Some(found),
                affected: None,
                may: None,
                object: None,
            },
            logic::PutObject::Arg(reference) => logic::Effect {
                kind: terms::EffectKind::ShuffleObjects { zone },
                follow_ups: [None, None, None, None],
                then: None,
                duration: terms::Duration::Instant,
                target: None,
                affected: None,
                may: None,
                object: Some(reference),
            },
            logic::PutObject::Selection(selection) => {
                card_text::choose(selection.count, selection.filter).then(|chosen| {
                    Self {
                        object: logic::PutObject::Arg(chosen.object()),
                    }
                    .into(library)
                })
            }
        }
    }
}

impl ShuffleArg for logic::PutObject {
    type Output = ShuffleInto;

    fn into_shuffle(self) -> Self::Output {
        ShuffleInto { object: self }
    }
}

impl ShuffleArg for logic::Target {
    type Output = ShuffleInto;

    fn into_shuffle(self) -> Self::Output {
        ShuffleInto {
            object: logic::PutObject::Target(self),
        }
    }
}

impl ShuffleArg for terms::ArgRef {
    type Output = ShuffleInto;

    fn into_shuffle(self) -> Self::Output {
        ShuffleInto {
            object: logic::PutObject::Arg(self),
        }
    }
}

impl ShuffleArg for terms::This {
    type Output = ShuffleInto;

    fn into_shuffle(self) -> Self::Output {
        ShuffleInto {
            object: logic::PutObject::from(self),
        }
    }
}

impl ShuffleArg for logic::Created {
    type Output = ShuffleInto;

    fn into_shuffle(self) -> Self::Output {
        ShuffleInto {
            object: logic::PutObject::from(self),
        }
    }
}

impl ShuffleArg for logic::Found {
    type Output = ShuffleInto;

    fn into_shuffle(self) -> Self::Output {
        ShuffleInto {
            object: logic::PutObject::from(self),
        }
    }
}

#[must_use]
pub fn shuffle<Arg: ShuffleArg>(arg: Arg) -> Arg::Output {
    arg.into_shuffle()
}
