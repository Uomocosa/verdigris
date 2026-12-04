use image::{Rgba, RgbaImage};

use crate::cards;

pub fn rounded_ring(
    target: &mut RgbaImage,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    border_width: f32,
    color: Rgba<u8>,
) {
    if border_width <= 0.0 {
        return;
    }
    let inset = border_width.min(width * 0.5).min(height * 0.5);
    let first_x = i32::try_from(cards::TiltedImage::whole_number(x.floor())).unwrap_or(i32::MAX);
    let last_x =
        i32::try_from(cards::TiltedImage::whole_number((x + width).ceil())).unwrap_or(i32::MIN);
    let first_y = i32::try_from(cards::TiltedImage::whole_number(y.floor())).unwrap_or(i32::MAX);
    let last_y =
        i32::try_from(cards::TiltedImage::whole_number((y + height).ceil())).unwrap_or(i32::MIN);
    for pixel_y in first_y..last_y {
        let centre_y = f32::from(i16::try_from(pixel_y).unwrap_or(i16::MAX)) + 0.5 - y;
        for pixel_x in first_x..last_x {
            let centre_x = f32::from(i16::try_from(pixel_x).unwrap_or(i16::MAX)) + 0.5 - x;
            let outer = cards::TiltedImage::rounded_corner_coverage(
                centre_x, centre_y, width, height, radius,
            );
            let inner_x = centre_x - inset;
            let inner_y = centre_y - inset;
            let inner_width = width - inset - inset;
            let inner_height = height - inset - inset;
            let inner = if inner_x < 0.0
                || inner_y < 0.0
                || inner_x > inner_width
                || inner_y > inner_height
            {
                0.0
            } else {
                cards::TiltedImage::rounded_corner_coverage(
                    inner_x,
                    inner_y,
                    inner_width,
                    inner_height,
                    (radius - inset).max(0.0),
                )
            };
            cards::TileShape::blend(target, pixel_x, pixel_y, color, (outer - inner).max(0.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::rounded_ring;

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(6, 6, Rgba([0, 0, 0, 0]));
        rounded_ring(
            &mut tile,
            0.0,
            0.0,
            6.0,
            6.0,
            1.0,
            1.0,
            Rgba([9, 8, 7, 255]),
        );
        assert_eq!(*tile.get_pixel(0, 3), Rgba([9, 8, 7, 255]));
        assert_eq!(*tile.get_pixel(3, 3), Rgba([0, 0, 0, 0]));
    }
}
