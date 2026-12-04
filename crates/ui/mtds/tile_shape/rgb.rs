use image::Rgba;

pub fn rgb(value: u32) -> Rgba<u8> {
    Rgba([
        u8::try_from((value >> 16) & 0xff).unwrap_or(u8::MAX),
        u8::try_from((value >> 8) & 0xff).unwrap_or(u8::MAX),
        u8::try_from(value & 0xff).unwrap_or(u8::MAX),
        u8::MAX,
    ])
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use crate::cards;

    use super::rgb;

    #[test]
    fn test_usage() {
        assert_eq!(rgb(cards::INK), Rgba([26, 26, 26, 255]));
        assert_eq!(rgb(cards::PARCHMENT_FROM), Rgba([242, 234, 216, 255]));
    }
}
