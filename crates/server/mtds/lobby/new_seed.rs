use crate::Lobby;

pub fn new_seed() -> u64 {
    let bytes: [u8; 8] = Lobby::random_bytes(8).try_into().unwrap_or([0; 8]);
    u64::from_le_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::new_seed;

    #[test]
    fn test_usage() {
        assert!(new_seed() != 0);
    }
}
