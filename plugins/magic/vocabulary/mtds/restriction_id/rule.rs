use crate::logic;
use crate::terms;

pub const fn rule(id: &'static str) -> logic::RestrictionId {
    logic::RestrictionId {
        card: id,
        kind: "",
        event: terms::EventId(""),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::rule;

    #[test]
    fn test_usage() {
        let id = rule("509.1a/untapped");
        assert_eq!(id.to_string(), "509.1a/untapped");
        assert_eq!(id, logic::RestrictionId::rule("509.1a/untapped"));
    }
}
