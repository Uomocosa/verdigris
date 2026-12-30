use crate::layout;

pub fn life_text_size(life: i32, scale: f32) -> f32 {
    let digits = f32::from(u16::try_from(life.to_string().len()).unwrap_or(u16::MAX));
    let full = 22.0 * scale;
    let fits = 16.0_f32.mul_add(-scale, layout::LIFE_PLATE_WIDTH_DESIGN * scale) / (0.52 * digits);
    full.min(fits).max(8.0 * scale)
}

#[cfg(test)]
mod tests {
    use super::life_text_size;

    #[test]
    fn test_usage() {
        assert_eq!(life_text_size(20, 1.0), 22.0);
        assert_eq!(life_text_size(1000, 1.0), 22.0);
        assert!(life_text_size(-1000, 1.0) < 22.0);
        assert_eq!(life_text_size(1000, 2.0), 44.0);
    }
}
