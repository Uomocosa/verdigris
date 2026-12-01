use crate::EngineError;
use crate::Scope;

pub trait ToDatalog {
    type Output;

    fn to_datalog(&self, scope: &mut Scope) -> Result<Self::Output, EngineError>;
}

#[cfg(test)]
mod tests {
    use crate::EngineError;
    use crate::Scope;
    use crate::Value;
    use crate::traits::to_datalog::ToDatalog;

    struct FixedValue;

    impl ToDatalog for FixedValue {
        type Output = Value;

        fn to_datalog(&self, _scope: &mut Scope) -> Result<Self::Output, EngineError> {
            Ok(Value::Int(1))
        }
    }

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("test/fixed");
        assert_eq!(FixedValue.to_datalog(&mut scope), Ok(Value::Int(1)));
    }
}
