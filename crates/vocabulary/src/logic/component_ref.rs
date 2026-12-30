use crate::datalog;
use crate::logic::component_identity::ComponentIdentity;
use crate::logic::entity_component::EntityComponent;
use crate::terms;

/// A reference to an ECS component used by a condition.
///
/// Plain data: the component's fixed `ComponentId` and nothing else (no
/// `TypeId`, no function), so a condition can be written as bytes. The
/// rule engine turns the id back into a component lookup in its one table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ComponentRef {
    pub id: terms::ComponentId,
}

impl ComponentRef {
    #[must_use]
    pub const fn of<C: ComponentIdentity>() -> Self {
        Self { id: C::ID }
    }

    #[must_use]
    pub const fn relation<C: EntityComponent>() -> Self {
        Self { id: C::ID }
    }

    #[must_use]
    pub fn datalog_symbol(self) -> Option<&'static str> {
        match *self.id {
            "creature" => Some(datalog::constants::CREATURE),
            "on_battlefield" => Some(datalog::constants::ON_BATTLEFIELD),
            "tapped" => Some(datalog::constants::TAPPED),
            "summoning_sick" => Some(datalog::constants::SUMMONING_SICK),
            "token" => Some(datalog::constants::TOKEN),
            "commander" => Some(datalog::constants::COMMANDER),
            "attacking" => Some(datalog::constants::ATTACKING),
            "blocked" => Some(datalog::constants::BLOCKED),
            "phased_out" => Some(datalog::constants::PHASED_OUT),
            "chosen_to_attack" => Some(datalog::constants::CHOSEN_TO_ATTACK),
            _ => None,
        }
    }
}

#[rustfmt::skip]
impl std::fmt::Debug for ComponentRef {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(formatter, "{}", *self.id) }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::ComponentRef;

    #[test]
    fn test_usage() {
        let tapped = ComponentRef::of::<terms::Tapped>();
        assert_eq!(tapped, ComponentRef::of::<terms::Tapped>());
        assert_ne!(tapped, ComponentRef::of::<terms::Creature>());
        assert_eq!(tapped.id, terms::ComponentId("tapped"));
        let owner = ComponentRef::relation::<terms::Owner>();
        assert_eq!(owner.id, terms::ComponentId("owner"));
        assert_eq!(format!("{tapped:?}"), "tapped");
        assert_eq!(
            ComponentRef::of::<terms::Creature>().datalog_symbol(),
            Some("creature")
        );
        assert_eq!(
            ComponentRef::of::<terms::OnBattlefield>().datalog_symbol(),
            Some("on_battlefield")
        );
        assert_eq!(
            ComponentRef::of::<terms::Tapped>().datalog_symbol(),
            Some("tapped")
        );
        assert_eq!(
            ComponentRef::of::<terms::SummoningSick>().datalog_symbol(),
            Some("summoning_sick")
        );
        assert_eq!(
            ComponentRef::of::<terms::Token>().datalog_symbol(),
            Some("token")
        );
        assert_eq!(
            ComponentRef::of::<terms::Attacking>().datalog_symbol(),
            Some("attacking")
        );
        assert_eq!(ComponentRef::of::<terms::Owner>().datalog_symbol(), None);
    }
}
