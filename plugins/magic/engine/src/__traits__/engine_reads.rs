use magic_vocabulary::logic::Filter;

use crate::basic::structs::{ObjectSnapshot, PlayerSnapshot};
use verdigris_plugin::ReadError;

pub trait EngineReads {
    fn read_players(&self) -> Result<Vec<PlayerSnapshot>, ReadError>;
    fn read_all(&self, filter: Filter) -> Result<Vec<ObjectSnapshot>, ReadError>;
    fn read_active_player(&self) -> Result<Option<u32>, ReadError>;
}

#[cfg(test)]
mod tests {
    use crate::FixedReads;

    use super::EngineReads;

    #[test]
    fn test_usage() {
        let reads = FixedReads::default();
        let as_trait: &dyn EngineReads = &reads;
        assert_eq!(as_trait.read_active_player(), Ok(None));
    }
}
