#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CardFace {
    Full,
    Field(f32),
    Back,
    Pile(f32),
    Inspect,
}

impl CardFace {
    #[must_use]
    pub const fn image_suffix(self) -> Option<&'static str> {
        match self {
            Self::Full | Self::Pile(_) | Self::Inspect => Some("__normal.jpg"),
            Self::Field(_) => Some("__art_crop.jpg"),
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
        assert_eq!(CardFace::Inspect.image_suffix(), Some("__normal.jpg"));
        assert_eq!(
            CardFace::Pile(crate::views::PILE_CARD_HEIGHT).image_suffix(),
            Some("__normal.jpg")
        );
        assert_eq!(
            CardFace::Field(crate::views::FIELD_TILE_HEIGHT).image_suffix(),
            Some("__art_crop.jpg")
        );
        assert_eq!(CardFace::Back.image_suffix(), None);
    }
}
