use crate::Lobby;
use crate::web;

pub fn new_code() -> String {
    let length = web::constants::CODE_LENGTH;
    Lobby::random_text(length, b"ABCDEFGHJKMNPQRSTVWXYZ23456789")
}

#[cfg(test)]
mod tests {
    use super::new_code;

    #[test]
    fn test_usage() {
        let code = new_code();
        assert_eq!(code.len(), 4);
        for banned in ['0', 'O', '1', 'I', 'L'] {
            assert!(!code.contains(banned), "code {code} contains {banned}");
        }
    }
}
