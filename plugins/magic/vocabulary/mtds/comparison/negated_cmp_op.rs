use crate::logic;

use frogmyr::CmpOp;

pub const fn negated_cmp_op(comparison: &logic::Comparison) -> CmpOp {
    match comparison {
        logic::Comparison::OrMore(_) => CmpOp::Lt,
        logic::Comparison::OrLess(_) => CmpOp::Gt,
        logic::Comparison::Exactly(_) => CmpOp::Ne,
        logic::Comparison::GreaterThan(_) => CmpOp::Le,
        logic::Comparison::LessThan(_) => CmpOp::Ge,
        logic::Comparison::Characteristic(operator, _)
        | logic::Comparison::PlayerQuantity(operator, _) => match operator {
            CmpOp::Eq => CmpOp::Ne,
            CmpOp::Ne => CmpOp::Eq,
            CmpOp::Lt => CmpOp::Ge,
            CmpOp::Le => CmpOp::Gt,
            CmpOp::Gt => CmpOp::Le,
            CmpOp::Ge => CmpOp::Lt,
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::negated_cmp_op;

    use frogmyr::CmpOp;

    #[test]
    fn test_usage() {
        assert_eq!(negated_cmp_op(&logic::Comparison::OrMore(1)), CmpOp::Lt);
        assert_eq!(negated_cmp_op(&logic::Comparison::Exactly(0)), CmpOp::Ne);
    }
}
