use std::io::Read as _;

pub fn random_bytes_from_path(path: &str, count: usize) -> Result<Vec<u8>, String> {
    let mut bytes = vec![0_u8; count];
    let mut file = std::fs::File::open(path)
        .map_err(|error| format!("could not read random bytes from {path}: {error}"))?;
    file.read_exact(&mut bytes)
        .map_err(|error| format!("could not read random bytes from {path}: {error}"))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::random_bytes_from_path;

    #[test]
    fn test_usage() {
        assert!(random_bytes_from_path("/nonexistent-verdigris/random", 16).is_err());
        #[cfg(not(target_family = "wasm"))]
        {
            let bytes = random_bytes_from_path("/dev/urandom", 16).expect("random bytes");
            assert_eq!(bytes.len(), 16);
        }
    }
}
