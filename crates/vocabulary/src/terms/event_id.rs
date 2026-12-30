use derive_more::Deref;

/// The name of a game event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct EventId(pub &'static str);

impl<'de> serde::Deserialize<'de> for EventId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        static INTERNED: std::sync::OnceLock<
            std::sync::Mutex<std::collections::HashSet<&'static str>>,
        > = std::sync::OnceLock::new();
        let owned = <String as serde::Deserialize>::deserialize(deserializer)?;
        let interned =
            INTERNED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        let mut guard = interned.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(existing) = guard.get(owned.as_str()) {
            let existing = *existing;
            drop(guard);
            return Ok(Self(existing));
        }
        let leaked: &'static str = Box::leak(owned.into_boxed_str());
        guard.insert(leaked);
        drop(guard);
        Ok(Self(leaked))
    }
}

impl From<EventId> for frogmyr::Value {
    fn from(id: EventId) -> Self {
        Self::Sym(*id)
    }
}
