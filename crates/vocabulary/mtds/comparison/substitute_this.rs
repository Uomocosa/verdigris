use crate::THIS;
use crate::logic;
use crate::terms;

pub fn substitute_this(comparison: &logic::Comparison, subject: terms::ArgId) -> logic::Comparison {
    match comparison {
        logic::Comparison::Characteristic(operator, of) => logic::Comparison::Characteristic(
            *operator,
            Box::new(of.as_ref().substitute_this(subject)),
        ),
        logic::Comparison::PlayerQuantity(operator, of) => logic::Comparison::PlayerQuantity(
            *operator,
            Box::new(terms::PlayerQuantityOf {
                quantity: of.quantity,
                player: match of.player {
                    terms::Subject::One(reference) if reference == terms::ArgRef::from(THIS) => {
                        terms::Subject::One(terms::ArgRef::Arg(subject))
                    }
                    other => other,
                },
            }),
        ),
        fixed => fixed.clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::substitute_this;

    use frogmyr::CmpOp;

    #[test]
    fn test_usage() {
        let of = terms::PlayerQuantity::Life.of(THIS);
        let comparison = logic::Comparison::PlayerQuantity(CmpOp::Gt, Box::new(of));
        assert_eq!(
            substitute_this(&comparison, events::Attack::PLAYER),
            logic::Comparison::PlayerQuantity(
                CmpOp::Gt,
                Box::new(terms::PlayerQuantity::Life.of(events::Attack::PLAYER))
            )
        );
    }
}
