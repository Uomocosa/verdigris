use crate::datalog;

pub fn with_name_budget<T>(new_names_left: usize, work: impl FnOnce() -> T) -> (T, usize) {
    let previous = datalog::symbols::ACTIVE_NAME_BUDGET
        .with(|budget| budget.borrow_mut().replace(new_names_left));
    let result = work();
    let left =
        datalog::symbols::ACTIVE_NAME_BUDGET.with(|budget| budget.borrow_mut().take()).unwrap_or(0);
    datalog::symbols::ACTIVE_NAME_BUDGET.with(|budget| *budget.borrow_mut() = previous);
    (result, left)
}

#[cfg(test)]
mod tests {
    use crate::datalog::Symbols;

    use super::with_name_budget;

    #[test]
    fn test_usage() {
        let (seen, left) = with_name_budget(1, || {
            (
                Symbols::deserialize_name(String::from("cardbytes-with-name-budget-test/only")),
                Symbols::deserialize_name(String::from("cardbytes-with-name-budget-test/extra")),
            )
        });
        assert!(seen.0.is_ok());
        assert!(seen.1.is_err(), "the second new name is over the budget");
        assert_eq!(left, 0);
    }
}
