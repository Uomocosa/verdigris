/// The type-level set of roles of one triggering event.
///
/// Each `#[derive(EventArgs)]` event gets its own zero-sized handle type from the derive; the event
/// itself is the compile-time set and `Handle` is what a card's closure receives. No handle ever
/// reaches stored card data: the closure runs once when the card is built.
pub trait RoleSet {
    type Handle;
}

/// The role set of a definition backed by no roles, or by several events at once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct NoRoles;

impl RoleSet for NoRoles {
    type Handle = Self;
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::{NoRoles, RoleSet};

    #[test]
    fn test_usage() {
        let handle: <NoRoles as RoleSet>::Handle = NoRoles;
        assert_eq!(handle, NoRoles);
        let definition = logic::Definition::<NoRoles>::from(logic::Condition::True);
        assert_eq!(definition.condition(), logic::Condition::True);
        let id = terms::DefinitionId("test/no-roles");
        let named = logic::Definition::<NoRoles>::new(id, || {
            logic::Definition::from(logic::Condition::True)
        })
        .named();
        assert_eq!(named.map(|named| named.id), Some(id));
    }
}
