#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardFace {
    Full,
    Field,
    Back,
    Pile,
}

impl CardFace {
    #[must_use]
    pub const fn image_suffix(self) -> Option<&'static str> {
        match self {
            Self::Full | Self::Pile => Some("__normal.jpg"),
            Self::Field => Some("__art_crop.jpg"),
            Self::Back => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CardFace;

    #[test]
    fn test_usage() {
        assert_eq!(CardFace::Full.image_suffix(), Some("__normal.jpg"));
        assert_eq!(CardFace::Pile.image_suffix(), Some("__normal.jpg"));
        assert_eq!(CardFace::Field.image_suffix(), Some("__art_crop.jpg"));
        assert_eq!(CardFace::Back.image_suffix(), None);
    }
}
