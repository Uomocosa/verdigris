use crate::Lobby;
use crate::web;

pub fn new_secret() -> Result<String, String> {
    Lobby::random_text(
        web::constants::SECRET_LENGTH,
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
    )
}

#[cfg(test)]
mod tests {
    use super::new_secret;

    #[test]
    fn test_usage() {
        let secret = new_secret().expect("a secret");
        assert_eq!(secret.len(), 24);
        assert!(secret.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        assert_ne!(new_secret().expect("a secret"), secret);
    }
}
