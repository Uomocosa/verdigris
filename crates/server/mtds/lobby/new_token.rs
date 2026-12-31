use crate::Lobby;
use crate::web;

pub fn new_token() -> Result<String, String> {
    use std::fmt::Write as _;
    let byte_count = web::constants::TOKEN_LENGTH / 2;
    let mut token = String::with_capacity(web::constants::TOKEN_LENGTH);
    for byte in Lobby::random_bytes(byte_count)? {
        let _written = write!(token, "{byte:02x}");
    }
    Ok(token)
}

#[cfg(test)]
mod tests {
    use super::new_token;

    #[test]
    fn test_usage() {
        let token = new_token().expect("a token");
        assert_eq!(token.len(), 32);
        assert!(token.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(new_token().expect("a token"), token);
    }
}
