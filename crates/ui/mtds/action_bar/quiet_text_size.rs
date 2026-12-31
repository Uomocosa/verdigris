const CHAR_WIDTH_EM: f32 = 0.56;

pub fn quiet_text_size(label: &str, box_width: f32, scale: f32) -> f32 {
    if scale < 1.0 {
        return 12.0;
    }
    let full = 12.5 * scale;
    let chars = f32::from(u16::try_from(label.chars().count()).unwrap_or(u16::MAX));
    let fits = 16.0_f32.mul_add(-scale, box_width) / (CHAR_WIDTH_EM * chars.max(1.0));
    full.min(fits).max(8.0 * scale)
}

#[cfg(test)]
mod tests {
    use super::{CHAR_WIDTH_EM, quiet_text_size};

    #[test]
    fn test_usage() {
        let label = "Pass until something happens";
        let size = quiet_text_size(label, 194.0, 1.0);
        let estimated =
            CHAR_WIDTH_EM * f32::from(u16::try_from(label.len()).unwrap_or(u16::MAX)) * size;
        assert!(
            estimated <= 194.0 - 16.0,
            "estimated {estimated} at size {size}"
        );
        assert!(size < 12.5, "the longest label shrinks a little");
        assert_eq!(quiet_text_size("Attack with all", 194.0, 1.0), 12.5);
        assert!(quiet_text_size(label, 388.0, 2.0) < 25.0);
        assert_eq!(
            quiet_text_size(label, 120.0, 0.4875),
            12.0,
            "on a phone the label wraps at a readable size"
        );
    }
}
