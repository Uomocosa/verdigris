use crate::logic;
use crate::terms;

pub fn counts_as(
    _: terms::This,
    definition: impl Into<logic::Definition>,
) -> logic::CountsAsDefinition {
    logic::CountsAsDefinition {
        definition: definition.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::LETHAL_DAMAGE;
    use crate::THIS;
    use crate::logic;

    use super::counts_as;

    #[test]
    fn test_usage() {
        assert_eq!(
            counts_as(THIS, LETHAL_DAMAGE).when(logic::Condition::True),
            LETHAL_DAMAGE.widened(logic::Condition::True)
        );
    }
}
