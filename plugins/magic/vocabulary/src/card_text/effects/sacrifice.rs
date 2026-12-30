use crate::logic;
use crate::terms;

pub trait SacrificeArg {
    type Output;

    fn into_sacrifice(self) -> Self::Output;
}

impl SacrificeArg for terms::Sacrificed {
    type Output = logic::CostOrEffect;

    fn into_sacrifice(self) -> Self::Output {
        let effect = logic::Effect::from(self.clone());
        match &self {
            Self::These(subject) if subject.is_this() => {
                logic::CostOrEffect::new(effect, logic::Cost::from(terms::SelfCost::Sacrifice))
            }
            Self::Chosen(selection) => match selection.fixed_count() {
                Some(count) => logic::CostOrEffect::new(
                    effect,
                    logic::Cost {
                        mana: logic::Mana::default(),
                        parts: vec![terms::CostPart::Sacrifice {
                            count,
                            filter: selection.filter.clone(),
                        }],
                    },
                ),
                None => logic::CostOrEffect::effect_only(effect),
            },
            Self::These(_) => logic::CostOrEffect::effect_only(effect),
        }
    }
}

impl SacrificeArg for terms::This {
    type Output = logic::CostOrEffect;

    fn into_sacrifice(self) -> Self::Output {
        terms::Sacrificed::from(self).into_sacrifice()
    }
}

impl SacrificeArg for terms::ArgRef {
    type Output = logic::CostOrEffect;

    fn into_sacrifice(self) -> Self::Output {
        terms::Sacrificed::from(self).into_sacrifice()
    }
}

impl SacrificeArg for logic::Created {
    type Output = logic::CostOrEffect;

    fn into_sacrifice(self) -> Self::Output {
        terms::Sacrificed::from(self).into_sacrifice()
    }
}

impl SacrificeArg for terms::Selection {
    type Output = logic::CostOrEffect;

    fn into_sacrifice(self) -> Self::Output {
        terms::Sacrificed::from(self).into_sacrifice()
    }
}

impl SacrificeArg for terms::AnyNumberOf {
    type Output = terms::EnteringSacrifice;

    fn into_sacrifice(self) -> Self::Output {
        terms::EnteringSacrifice::from(self)
    }
}

#[must_use]
pub fn sacrifice<Arg: SacrificeArg>(what: Arg) -> Arg::Output {
    what.into_sacrifice()
}
