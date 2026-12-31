use bevy::prelude::App;

pub enum PluginChange {
    Replace {
        id: String,
        apply: Box<dyn FnOnce(&mut App) + Send>,
    },
    Add {
        apply: Box<dyn FnOnce(&mut App) + Send>,
    },
    WasmReplace {
        id: String,
        apply: Box<dyn FnOnce(&mut App) + Send>,
    },
    AddWithWasm {
        event: String,
        apply: Box<dyn FnOnce(&mut App) + Send>,
    },
    Remove {
        id: String,
    },
}

impl std::fmt::Debug for PluginChange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Replace { id, .. } => write!(formatter, "Replace({id})"),
            Self::Add { .. } => write!(formatter, "Add"),
            Self::WasmReplace { id, .. } => write!(formatter, "WasmReplace({id})"),
            Self::AddWithWasm { event, .. } => write!(formatter, "AddWithWasm({event})"),
            Self::Remove { id } => write!(formatter, "Remove({id})"),
        }
    }
}

impl PartialEq for PluginChange {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Replace { id, .. }, Self::Replace { id: other_id, .. })
            | (Self::WasmReplace { id, .. }, Self::WasmReplace { id: other_id, .. })
            | (Self::Remove { id }, Self::Remove { id: other_id }) => id == other_id,
            (
                Self::AddWithWasm { event, .. },
                Self::AddWithWasm {
                    event: other_event, ..
                },
            ) => event == other_event,
            (Self::Add { .. }, Self::Add { .. }) => true,
            _ => false,
        }
    }
}

impl Eq for PluginChange {}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::plugins::PluginChange;
    use magic_vocabulary::logic::Outcome;

    #[test]
    fn test_usage() {
        fn apply(_app: &mut App) {}
        let first = PluginChange::Replace {
            id: String::from("701.17a"),
            apply: Box::new(apply),
        };
        let same_id = PluginChange::Replace {
            id: String::from("701.17a"),
            apply: Box::new(apply),
        };
        let removed = PluginChange::Remove {
            id: String::from("701.17a"),
        };
        assert_eq!(first, same_id);
        assert_ne!(first, removed);
        let _ = Outcome::nothing();
    }
}
