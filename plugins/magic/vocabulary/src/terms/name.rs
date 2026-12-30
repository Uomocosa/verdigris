use derive_more::Deref;

use crate::terms;

/// The names of one object (201.2a).
#[derive(Debug, Clone, Default, Deref)]
pub struct Name {
    pub names: Vec<terms::CardName>,
}

#[rustfmt::skip]
impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool { self.iter().any(|name| !name.is_empty() && other.iter().any(|candidate| candidate == name)) }
}

#[cfg(test)]
mod tests {
    use crate::terms::CardName;

    use super::Name;

    #[test]
    fn test_usage() {
        let named = |names: &[&str]| Name {
            names: names.iter().map(|name| CardName::from(*name)).collect(),
        };
        assert_eq!(
            named(&["Isamaru, Hound of Konda"]),
            named(&["Isamaru, Hound of Konda"])
        );
        assert_eq!(
            named(&["A", "B"]),
            named(&["B", "C"]),
            "201.2a: one name in common is enough"
        );
        assert!(!(named(&["A"]) == named(&["B"])));
        assert!(
            !(Name::default() == Name::default()),
            "201.2a: an object with no name has not the same name as another object with no name"
        );
        assert!(!(named(&["A"]) == Name::default()));
    }
}
