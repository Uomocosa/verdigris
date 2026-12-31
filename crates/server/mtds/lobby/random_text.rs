use crate::Lobby;

pub fn random_text(length: usize, alphabet: &'static [u8]) -> Result<String, String> {
    let radix = u32::try_from(alphabet.len()).unwrap_or(1);
    let limit = 256_u32.saturating_sub(256_u32.rem_euclid(radix));
    let mut text = String::with_capacity(length);
    while text.len() < length {
        for byte in Lobby::random_bytes(32)? {
            let value = u32::from(byte);
            if value >= limit {
                continue;
            }
            let index = usize::try_from(value.rem_euclid(radix)).unwrap_or(0);
            let chosen = alphabet.get(index).copied().unwrap_or(b'A');
            text.push(char::from(chosen));
            if text.len() >= length {
                break;
            }
        }
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::random_text;

    #[test]
    fn test_usage() {
        let text = random_text(8, b"AB").expect("random text");
        assert_eq!(text.len(), 8);
        assert!(text.bytes().all(|byte| byte == b'A' || byte == b'B'));
    }
}
