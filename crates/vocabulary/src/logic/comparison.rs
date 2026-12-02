use frogmyr::CmpOp;
use frogmyr::EngineError;
use frogmyr::Scope;
use frogmyr::traits::to_datalog::ToDatalog;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// How a quantity is compared with a threshold in a condition.
pub enum Comparison {
    OrMore(i32),
    OrLess(i32),
    Exactly(i32),
    GreaterThan(i32),
    LessThan(i32),
}

impl ToDatalog for Comparison {
    type Output = CmpOp;

    fn to_datalog(&self, _scope: &mut Scope) -> Result<Self::Output, EngineError> {
        match self {
            Self::OrMore(_) => Ok(CmpOp::Ge),
            Self::OrLess(_) => Ok(CmpOp::Le),
            Self::Exactly(_) => Ok(CmpOp::Eq),
            Self::GreaterThan(_) => Ok(CmpOp::Gt),
            Self::LessThan(_) => Ok(CmpOp::Lt),
        }
    }
}

impl Comparison {
    #[must_use]
    pub const fn holds(self, value: i32) -> bool {
        match self {
            Self::OrMore(threshold) => value >= threshold,
            Self::OrLess(threshold) => value <= threshold,
            Self::Exactly(threshold) => value == threshold,
            Self::GreaterThan(threshold) => value > threshold,
            Self::LessThan(threshold) => value < threshold,
        }
    }

    #[must_use]
    pub fn threshold(self) -> i64 {
        match self {
            Self::OrMore(threshold)
            | Self::OrLess(threshold)
            | Self::Exactly(threshold)
            | Self::GreaterThan(threshold)
            | Self::LessThan(threshold) => i64::from(threshold),
        }
    }

    #[must_use]
    pub(crate) const fn negated_cmp_op(self) -> CmpOp {
        match self {
            Self::OrMore(_) => CmpOp::Lt,
            Self::OrLess(_) => CmpOp::Gt,
            Self::Exactly(_) => CmpOp::Ne,
            Self::GreaterThan(_) => CmpOp::Le,
            Self::LessThan(_) => CmpOp::Ge,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Comparison;

    use frogmyr::CmpOp;
    use frogmyr::Scope;
    use frogmyr::traits::to_datalog::ToDatalog;

    #[test]
    fn test_usage() {
        assert!(Comparison::OrMore(2).holds(2));
        assert!(!Comparison::OrMore(2).holds(1));
        assert!(Comparison::GreaterThan(2).holds(3));
        assert!(Comparison::Exactly(2).holds(2));
        assert!(Comparison::OrLess(2).holds(1));
        assert!(Comparison::LessThan(2).holds(1));
        let mut scope = Scope::new("test/comparison");
        assert_eq!(Comparison::Exactly(0).to_datalog(&mut scope), Ok(CmpOp::Eq));
        assert_eq!(Comparison::Exactly(0).threshold(), 0);
        assert_eq!(Comparison::OrMore(1).negated_cmp_op(), CmpOp::Lt);
    }
}
