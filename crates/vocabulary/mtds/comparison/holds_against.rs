use crate::logic;

use frogmyr::CmpOp;

pub const fn holds_against(comparison: &logic::Comparison, value: i32, threshold: i32) -> bool {
    match comparison {
        logic::Comparison::Characteristic(operator, _) => match operator {
            CmpOp::Eq => value == threshold,
            CmpOp::Ne => value != threshold,
            CmpOp::Lt => value < threshold,
            CmpOp::Le => value <= threshold,
            CmpOp::Gt => value > threshold,
            CmpOp::Ge => value >= threshold,
        },
        fixed => fixed.holds(value),
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::logic;
    use crate::terms;

    use super::holds_against;

    use frogmyr::CmpOp;

    #[test]
    fn test_usage() {
        assert!(holds_against(&logic::Comparison::OrMore(2), 2, 0));
        let relative = logic::Comparison::Characteristic(
            CmpOp::Gt,
            Box::new(terms::Characteristic::Power.of(THIS)),
        );
        assert!(holds_against(&relative, 3, 2));
        assert!(!holds_against(&relative, 2, 2));
    }
}
