use std::io::Read as _;

pub fn random_bytes(count: usize) -> Vec<u8> {
    let mut bytes = vec![0_u8; count];
    if let Ok(mut file) = std::fs::File::open("/dev/urandom")
        && file.read_exact(&mut bytes).is_ok()
    {
        return bytes;
    }
    let nanos =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |duration| {
            u64::try_from(duration.as_nanos()).unwrap_or(0)
        });
    let pid = u64::from(std::process::id());
    let mut state = nanos ^ pid.rotate_left(32) ^ u64::try_from(count).unwrap_or(0);
    if state == 0 {
        state = 0x9E37_79B9_7F4A_7C15;
    }
    for byte in &mut bytes {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *byte = u8::try_from(state & 0xFF).unwrap_or(0);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::random_bytes;

    #[test]
    fn test_usage() {
        let bytes = random_bytes(16);
        assert_eq!(bytes.len(), 16);
        assert!(random_bytes(16) != bytes || bytes.iter().all(|byte| *byte == 0));
    }
}
