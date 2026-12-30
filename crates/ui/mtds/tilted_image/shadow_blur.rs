pub fn shadow_blur(alpha: &[f32], width: usize, height: usize, radius: usize) -> Vec<f32> {
    let index_of = |x: usize, y: usize| {
        y.checked_mul(width).and_then(|row| row.checked_add(x)).unwrap_or(usize::MAX)
    };
    if radius == 0 || width == 0 || height == 0 {
        alpha.to_vec()
    } else {
        let window = f32::from(
            u16::try_from(radius.saturating_mul(2).saturating_add(1)).unwrap_or(u16::MAX),
        );
        let value_at = |values: &[f32], index: usize| values.get(index).copied().unwrap_or(0.0);
        let mut horizontal = vec![0.0_f32; width.saturating_mul(height)];
        for y in 0..height {
            let row_start = y.saturating_mul(width);
            let first_hi = radius.min(width.saturating_sub(1));
            let mut sum: f32 =
                (0..=first_hi).map(|x| value_at(alpha, row_start.saturating_add(x))).sum();
            for x in 0..width {
                if let Some(out) = horizontal.get_mut(row_start.saturating_add(x)) {
                    *out = sum / window;
                }
                let add_index = x.saturating_add(radius).saturating_add(1);
                if add_index < width {
                    sum += value_at(alpha, row_start.saturating_add(add_index));
                }
                if x >= radius {
                    sum -= value_at(alpha, row_start.saturating_add(x.saturating_sub(radius)));
                }
            }
        }
        let mut blurred = vec![0.0_f32; width.saturating_mul(height)];
        for x in 0..width {
            let first_hi = radius.min(height.saturating_sub(1));
            let mut sum: f32 = (0..=first_hi).map(|y| value_at(&horizontal, index_of(x, y))).sum();
            for y in 0..height {
                if let Some(slot) = blurred.get_mut(index_of(x, y)) {
                    *slot = sum / window;
                }
                let add_y = y.saturating_add(radius).saturating_add(1);
                if add_y < height {
                    sum += value_at(&horizontal, index_of(x, add_y));
                }
                if y >= radius {
                    sum -= value_at(&horizontal, index_of(x, y.saturating_sub(radius)));
                }
            }
        }
        blurred
    }
}

#[cfg(test)]
mod tests {
    use crate::cards::TiltedImage;

    use super::shadow_blur;

    #[test]
    fn test_usage() {
        let alpha = vec![0.0, 1.0, 0.0];
        let blurred = shadow_blur(&alpha, 3, 1, 1);
        assert_eq!(blurred.len(), 3);
        assert!(blurred[1] > alpha[0]);
        let straight = TiltedImage::shadow_blur(&alpha, 3, 1, 0);
        assert_eq!(straight, alpha);
    }
}
