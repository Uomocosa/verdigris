use crate::Badge;

pub fn svg(badge: Badge, x: f32, y: f32, size: f32) -> String {
    let scale = size / 24.0;
    let inner = match badge {
        Badge::Flying => {
            "<path fill=\"#f3ead0\" d=\"M2 13C6 6 13 3 22 3c-2 3-4 4-6 5 2 0 3 0 4-.5C18 11 15 12 13 12.500c1 .4 2 .4 3 .2C13 17 8 19 2 21c1-3 1-5 0-8z\"/>"
        }
        Badge::Deathtouch => {
            "<path fill=\"#f3ead0\" d=\"M12 2c4 6 7 9 7 13a7 7 0 0 1-14 0c0-4 3-7 7-13z\"/><path stroke=\"#14171c\" stroke-width=\"2\" d=\"M9 13l6 6m0-6l-6 6\"/>"
        }
        Badge::Lifelink => {
            "<path fill=\"#f3ead0\" d=\"M12 21C5 15 2 12 2 8a5 5 0 0 1 10-2 5 5 0 0 1 10 2c0 4-3 7-10 13z\"/>"
        }
        Badge::FirstStrike => {
            "<path fill=\"#f3ead0\" d=\"M21 3l-2 6-9 9-4-4 9-9zM4 13l7 7-2 1-2.500-2.500L4 21l-1-1 2.500-2.500L3 15z\"/>"
        }
        Badge::Protection => {
            "<path fill=\"#f3ead0\" d=\"M12 2l9 3c0 8-3 14-9 17C6 19 3 13 3 5z\"/>"
        }
        Badge::Trample => {
            "<path fill=\"#f3ead0\" d=\"M5 21c-2-4-2-7 0-9l-1-7 3 5 1-8 3 8h2l3-8 1 8 3-5-1 7c2 2 2 5 0 9l-3-3-4 4-4-4z\"/>"
        }
        Badge::Reach => {
            "<path fill=\"none\" stroke=\"#f3ead0\" stroke-width=\"2.500\" d=\"M5 3c12 1 16 6 16 16M5 3l1 6M5 3l6-1M21 19L5 3M3 21L14 10\"/>"
        }
        Badge::DoubleStrike => {
            "<path fill=\"#f3ead0\" d=\"M20 2l-8 7 3 1-7 8 1-6-5 5 4-9 3 1 9-7z\"/>"
        }
        Badge::Haste => "<path fill=\"#f3ead0\" d=\"M13 2L4 13h5l-1 9 9-11h-5z\"/>",
        Badge::Hexproof => {
            "<circle cx=\"12\" cy=\"12\" r=\"8\" fill=\"none\" stroke=\"#f3ead0\" stroke-width=\"2.5\"/><circle cx=\"12\" cy=\"12\" r=\"2.5\" fill=\"#f3ead0\"/>"
        }
        Badge::Indestructible => "<path fill=\"#f3ead0\" d=\"M12 2l8 10-8 10-8-10z\"/>",
        Badge::Menace => {
            "<path fill=\"#f3ead0\" d=\"M2 10c3-4 6-6 10-6s7 2 10 6c-3 4-6 6-10 6s-7-2-10-6z\"/><circle cx=\"12\" cy=\"10\" r=\"3\" fill=\"#14171c\"/>"
        }
        Badge::Vigilance => {
            "<path fill=\"none\" stroke=\"#f3ead0\" stroke-width=\"2.5\" d=\"M4 12c2-5 5-7 8-7s6 2 8 7c-2 5-5 7-8 7s-6-2-8-7z\"/><path fill=\"#f3ead0\" d=\"M10 12l2 2 4-5\" stroke=\"#14171c\" stroke-width=\"1.5\"/>"
        }
    };
    format!("<g transform=\"translate({x} {y}) scale({scale})\">{inner}</g>")
}

// no test_usage necessary
