use verdigris_rule_engine::turns;

pub fn step_label(step: turns::Step) -> String {
    let debug = format!("{step:?}");
    let mut label = String::with_capacity(debug.len().saturating_add(3));
    for (index, character) in debug.char_indices() {
        if index > 0 && character.is_uppercase() {
            label.push(' ');
        }
        label.push(character);
    }
    label
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use verdigris_rule_engine::turns;

    use super::step_label;

    #[test]
    fn test_usage() {
        assert_eq!(step_label(turns::Step::PrecombatMain), "Precombat Main");
    }

    #[rstest]
    #[case(turns::Step::Untap, "Untap")]
    #[case(turns::Step::DeclareAttackers, "Declare Attackers")]
    #[case(turns::Step::SecondCombatDamage, "Second Combat Damage")]
    #[case(turns::Step::PostcombatMain, "Postcombat Main")]
    fn inserts_a_space_before_each_inner_capital(
        #[case] step: turns::Step,
        #[case] expected: &str,
    ) {
        assert_eq!(step_label(step), expected);
    }
}
