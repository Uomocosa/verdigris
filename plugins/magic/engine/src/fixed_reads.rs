use magic_vocabulary::logic::Filter;
use verdigris_plugin::ReadError;

use crate::traits::engine_reads::EngineReads;
use crate::{ObjectSnapshot, PlayerSnapshot};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FixedReads {
    pub players: Vec<PlayerSnapshot>,
    pub active_player: Option<u32>,
    pub objects: Vec<ObjectSnapshot>,
}

#[rustfmt::skip]
impl EngineReads for FixedReads {
    fn read_players(&self) -> Result<Vec<PlayerSnapshot>, ReadError> { Ok(self.players.clone()) }

    fn read_all(&self, _filter: Filter) -> Result<Vec<ObjectSnapshot>, ReadError> { Ok(self.objects.clone()) }

    fn read_active_player(&self) -> Result<Option<u32>, ReadError> { Ok(self.active_player) }
}

#[cfg(test)]
mod tests {
    use crate::traits::engine_reads::EngineReads;

    use super::FixedReads;

    #[test]
    fn test_usage() {
        let reads = FixedReads {
            active_player: Some(3),
            ..FixedReads::default()
        };
        assert_eq!(reads.read_active_player(), Ok(Some(3)));
    }
}
