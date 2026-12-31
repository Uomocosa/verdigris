use crate::{ClientMessage, ServerMessage};

impl ClientMessage {
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        postcard::to_allocvec(self).unwrap_or_default()
    }
}

impl ServerMessage {
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        postcard::from_bytes(bytes).ok()
    }
}

#[cfg(test)]
mod tests {
    use crate::{ClientMessage, GameFormat, ServerMessage};

    #[test]
    fn test_usage() {
        let client = ClientMessage::CreateGame {
            format: GameFormat::OneVsOne,
            deck: None,
        };
        let back: ClientMessage =
            postcard::from_bytes(&client.to_bytes()).expect("the client bytes decode");
        assert_eq!(back, client);
        let server = ServerMessage::WaitingForOtherPlayer;
        let bytes = postcard::to_allocvec(&server).expect("the server message serializes");
        assert_eq!(ServerMessage::from_bytes(&bytes), Some(server));
        assert_eq!(ServerMessage::from_bytes(b"garbage"), None);
    }
}
