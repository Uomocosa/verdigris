use crate::Lobby;

pub fn new_seed() -> Result<u64, String> {
    let bytes: [u8; 8] = Lobby::random_bytes(8)?
        .try_into()
        .map_err(|_| "could not read random bytes from /dev/urandom".to_owned())?;
    Ok(u64::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::new_seed;

    #[test]
    fn test_usage() {
        assert!(new_seed().expect("a seed") != 0);
    }
}
