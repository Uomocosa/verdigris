#[macro_export]
macro_rules! rules {
    ($($rule:path),+ $(,)?) => {
        vec![$($crate::ListedRule::new($rule)),+]
    };
}

// no test_usage necessary
