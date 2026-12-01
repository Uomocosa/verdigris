use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct EventId(pub &'static str);

impl From<EventId> for frogmyr::Value {
    fn from(id: EventId) -> Self {
        Self::Sym(*id)
    }
}

#[cfg(test)]
mod tests {
    use super::EventId;

    #[test]
    fn test_usage() {
        assert_eq!(
            frogmyr::Value::from(EventId("120.3/deal-damage")),
            frogmyr::Value::Sym("120.3/deal-damage")
        );
    }
}
