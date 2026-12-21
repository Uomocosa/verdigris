use bevy::prelude::Entity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedSubject {
    Unnamed,
    Named(Option<Entity>),
}

impl NamedSubject {
    #[must_use]
    pub fn resolve(
        self,
        permanent_target: Option<Entity>,
        chosen_target: Option<Entity>,
        fallback: Option<Entity>,
    ) -> Option<Entity> {
        match self {
            Self::Named(named) => named,
            Self::Unnamed => chosen_target.or(permanent_target).or(fallback),
        }
    }
}

#[rustfmt::skip]
impl NamedSubject {
    #[must_use] pub const fn is_named(self) -> bool { matches!(self, Self::Named(_)) }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use super::NamedSubject;

    #[test]
    fn test_usage() {
        let named = Entity::from_raw_u32(1).unwrap();
        let chosen = Entity::from_raw_u32(2).unwrap();
        assert_eq!(
            NamedSubject::Named(Some(named)).resolve(Some(chosen), Some(named), Some(chosen)),
            Some(named)
        );
        assert_eq!(
            NamedSubject::Named(None).resolve(Some(chosen), Some(named), Some(named)),
            None
        );
        assert_eq!(
            NamedSubject::Unnamed.resolve(None, Some(chosen), Some(named)),
            Some(chosen)
        );
        assert_eq!(
            NamedSubject::Unnamed.resolve(Some(named), None, Some(chosen)),
            Some(named)
        );
        assert!(NamedSubject::Named(None).is_named());
        assert!(!NamedSubject::Unnamed.is_named());
    }
}
