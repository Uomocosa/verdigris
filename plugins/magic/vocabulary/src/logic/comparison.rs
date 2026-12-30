use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use frogmyr::CmpOp;
use frogmyr::EngineError;
use frogmyr::Scope;
use frogmyr::traits::to_datalog::ToDatalog;

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
/// How a quantity is compared with a threshold in a condition.
pub enum Comparison {
    OrMore(i32),
    OrLess(i32),
    Exactly(i32),
    GreaterThan(i32),
    LessThan(i32),
    /// The quantity is compared with another object's characteristic (CR 702.118b).
    Characteristic(
        #[serde(
            serialize_with = "serialize_cmp_op",
            deserialize_with = "deserialize_cmp_op"
        )]
        CmpOp,
        Box<terms::CharacteristicOf>,
    ),
    /// The quantity is compared with another player's quantity (dethrone 702.105a).
    PlayerQuantity(
        #[serde(
            serialize_with = "serialize_cmp_op",
            deserialize_with = "deserialize_cmp_op"
        )]
        CmpOp,
        Box<terms::PlayerQuantityOf>,
    ),
}

fn serialize_cmp_op<S>(
    op: &impl std::borrow::Borrow<CmpOp>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let index = match op.borrow() {
        CmpOp::Eq => 0_u8,
        CmpOp::Ne => 1,
        CmpOp::Lt => 2,
        CmpOp::Le => 3,
        CmpOp::Gt => 4,
        CmpOp::Ge => 5,
    };
    serializer.serialize_u8(index)
}

fn deserialize_cmp_op<'de, D>(deserializer: D) -> Result<CmpOp, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let index = <u8 as serde::Deserialize>::deserialize(deserializer)?;
    match index {
        0 => Ok(CmpOp::Eq),
        1 => Ok(CmpOp::Ne),
        2 => Ok(CmpOp::Lt),
        3 => Ok(CmpOp::Le),
        4 => Ok(CmpOp::Gt),
        5 => Ok(CmpOp::Ge),
        other => Err(serde::de::Error::custom(format!(
            "comparison operator index {other} is not one of 0..=5"
        ))),
    }
}

#[rustfmt::skip]
impl ToDatalog for Comparison {
    type Output = CmpOp;
    fn to_datalog(&self, _scope: &mut Scope) -> Result<Self::Output, EngineError> { Ok(self.operator()) }
}

impl Comparison {
    /// A comparison with a fixed number, if it has one.
    #[must_use]
    pub const fn fixed(&self) -> Option<i32> {
        match self {
            Self::OrMore(threshold)
            | Self::OrLess(threshold)
            | Self::Exactly(threshold)
            | Self::GreaterThan(threshold)
            | Self::LessThan(threshold) => Some(*threshold),
            Self::Characteristic(..) | Self::PlayerQuantity(..) => None,
        }
    }

    /// Answer a comparison against a fixed threshold. Object-relative comparisons are answered by
    /// `holds_against` with the other object's characteristic value.
    #[must_use]
    pub const fn holds(&self, value: i32) -> bool {
        match self {
            Self::OrMore(threshold) => value >= *threshold,
            Self::OrLess(threshold) => value <= *threshold,
            Self::Exactly(threshold) => value == *threshold,
            Self::GreaterThan(threshold) => value > *threshold,
            Self::LessThan(threshold) => value < *threshold,
            Self::Characteristic(..) | Self::PlayerQuantity(..) => false,
        }
    }

    pub(crate) const fn operator(&self) -> CmpOp {
        match self {
            Self::OrMore(_) => CmpOp::Ge,
            Self::OrLess(_) => CmpOp::Le,
            Self::Exactly(_) => CmpOp::Eq,
            Self::GreaterThan(_) => CmpOp::Gt,
            Self::LessThan(_) => CmpOp::Lt,
            Self::Characteristic(operator, _) | Self::PlayerQuantity(operator, _) => *operator,
        }
    }
}

#[atomic_delegates]
impl Comparison {
    /// Answer the comparison with an explicitly evaluated threshold, fixed or from another object.
    #[must_use]
    pub fn holds_against(&self, value: i32, threshold: i32) -> bool {}
}

#[atomic_delegates]
impl Comparison {
    pub(crate) fn negated_cmp_op(&self) -> CmpOp {}

    /// The ability's source, written as `THIS` in the compared object, becomes the restricted role.
    #[must_use]
    pub(crate) fn substitute_this(&self, subject: terms::ArgId) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::events;
    use crate::terms;

    use super::Comparison;

    use frogmyr::CmpOp;

    #[test]
    fn test_usage() {
        assert!(Comparison::OrMore(2).holds(2));
        assert!(!Comparison::OrMore(2).holds(1));
        assert!(Comparison::GreaterThan(2).holds(3));
        assert!(Comparison::Exactly(2).holds(2));
        assert!(Comparison::OrLess(2).holds(1));
        assert!(Comparison::LessThan(2).holds(1));
        assert_eq!(Comparison::Exactly(0).fixed(), Some(0));
        assert_eq!(Comparison::OrMore(1).negated_cmp_op(), CmpOp::Lt);
    }

    #[test]
    fn a_comparison_against_another_object_uses_its_characteristic() {
        let of = terms::Characteristic::Power.of(THIS);
        let comparison = Comparison::Characteristic(CmpOp::Gt, Box::new(of));
        let restricted = events::DeclareBlocker::ATTACKER;
        assert_eq!(
            comparison.substitute_this(restricted),
            Comparison::Characteristic(
                CmpOp::Gt,
                Box::new(terms::Characteristic::Power.of(restricted))
            )
        );
        assert_eq!(comparison.fixed(), None);
        assert!(comparison.holds_against(3, 2));
        assert!(!comparison.holds_against(2, 2));
        assert_eq!(comparison.negated_cmp_op(), CmpOp::Le);
    }

    #[test]
    fn a_comparison_against_another_players_quantity_uses_its_value() {
        use crate::terms::arg_ref::ATTACKED_PLAYER;

        let of = terms::PlayerQuantity::Life.of(ATTACKED_PLAYER);
        let comparison = Comparison::PlayerQuantity(CmpOp::Gt, Box::new(of));
        assert_eq!(comparison.fixed(), None);
        assert!(comparison.holds_against(25, 20));
        assert!(!comparison.holds_against(20, 20));
        assert_eq!(comparison.negated_cmp_op(), CmpOp::Le);
        assert_eq!(
            comparison.substitute_this(events::Attack::PLAYER),
            comparison
        );
    }
}
