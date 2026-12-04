pub fn rotated_bounds(width: f32, height: f32, degrees: f32) -> (f32, f32) {
    let radians = degrees.to_radians();
    let cosine = radians.cos().abs();
    let sine = radians.sin().abs();
    let cosine = if cosine < 1.0e-6 { 0.0 } else { cosine };
    let sine = if sine < 1.0e-6 { 0.0 } else { sine };
    (
        width.mul_add(cosine, height * sine).ceil(),
        width.mul_add(sine, height * cosine).ceil(),
    )
}

#[cfg(test)]
mod tests {
    use super::rotated_bounds;

    #[test]
    fn test_usage() {
        let (rotated_width, rotated_height) = rotated_bounds(136.0, 190.0, 12.0);
        assert!(rotated_width > 136.0);
        assert!(rotated_height > 190.0);
    }

    #[test]
    fn quarter_turn_swaps_the_box() {
        assert_eq!(rotated_bounds(136.0, 190.0, 90.0), (190.0, 136.0));
        assert_eq!(rotated_bounds(136.0, 190.0, 0.0), (136.0, 190.0));
    }
}
