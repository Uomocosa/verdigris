use crate::Badge;

pub fn svg(badge: Badge, x: f32, y: f32, size: f32) -> String {
    let scale = size / 24.0;
    let inner = match badge {
        Badge::Flying => {
            "<path fill=\"#f3ead0\" d=\"M2 14C5 7 12 3 22 2c-1 4-3 6-5 7 2 0 4-.5 5-1.5C20 11 17 13 14 13c1 .8 2 1 3 .8C14 17 9 20 3 21c1-2 1-4 0-7z\"/><path stroke=\"#14171c\" stroke-width=\"1.8\" stroke-linecap=\"round\" fill=\"none\" d=\"M9 16l6-5M6 12l5-3\"/>"
        }
        Badge::Deathtouch => {
            "<path fill=\"#f3ead0\" d=\"M12 2c4 6 7 9 7 13a7 7 0 0 1-14 0c0-4 3-7 7-13z\"/><path stroke=\"#14171c\" stroke-width=\"2.5\" stroke-linecap=\"round\" fill=\"none\" d=\"M9 13l6 6m0-6l-6 6\"/>"
        }
        Badge::Lifelink => {
            "<path fill=\"#f3ead0\" d=\"M12 21C5 15 2 12 2 8a5 5 0 0 1 10-2 5 5 0 0 1 10 2c0 4-3 7-10 13z\"/>"
        }
        Badge::FirstStrike => {
            "<path stroke=\"#f3ead0\" stroke-width=\"3\" stroke-linecap=\"round\" fill=\"none\" d=\"M6 18L19 5M7 11l6 6\"/><circle cx=\"5\" cy=\"19\" r=\"2\" fill=\"#f3ead0\"/>"
        }
        Badge::DoubleStrike => {
            "<path stroke=\"#f3ead0\" stroke-width=\"2.5\" stroke-linecap=\"round\" fill=\"none\" d=\"M6 19L18 7M18 19L6 7M4 15l3 3M20 15l-3 3\"/><circle cx=\"5\" cy=\"20\" r=\"1.8\" fill=\"#f3ead0\"/><circle cx=\"19\" cy=\"20\" r=\"1.8\" fill=\"#f3ead0\"/>"
        }
        Badge::Protection => {
            "<path fill=\"#f3ead0\" d=\"M12 2l9 3v6c0 6-4 10-9 11C8 21 3 17 3 11V5z\"/>"
        }
        Badge::Trample => {
            "<path fill=\"#f3ead0\" d=\"M8 2h8l1 7c2 1 3 3 3 5H4c0-2 1-4 3-5z\"/><path stroke=\"#f3ead0\" stroke-width=\"2\" stroke-linecap=\"round\" fill=\"none\" d=\"M3 19l4-1M9 21l2-3M14 21l1-3M18 19l3-2\"/>"
        }
        Badge::Reach => {
            "<path fill=\"#f3ead0\" d=\"M12 22c-5 0-8-3-8-7l-1-8c-.2-2 2-3 3-1l2 4V5c0-2 2-2 3 0v5V4c0-2 3-2 3 0v6V5c0-2 2-2 3 0l1 5 2-4c1-2 3-1 3 1l-1 8c0 4-3 7-8 7z\"/>"
        }
        Badge::Haste => "<path fill=\"#f3ead0\" d=\"M13 2L4 13h5l-1 9 9-11h-5z\"/>",
        Badge::Hexproof => {
            "<path fill=\"#f3ead0\" d=\"M12 2l9 5v10l-9 5-9-5V7z\"/><path fill=\"#14171c\" d=\"M12 6.5l5 3v5l-5 3-5-3v-5z\"/><circle cx=\"12\" cy=\"12\" r=\"2.2\" fill=\"#f3ead0\"/>"
        }
        Badge::Indestructible => {
            "<path fill=\"#f3ead0\" d=\"M6 3h12l4 7-10 11L2 10z\"/><path stroke=\"#14171c\" stroke-width=\"1.8\" fill=\"none\" d=\"M2 10h20M6 3L8 10l4 11 4-11 2-7\"/>"
        }
        Badge::Menace => {
            "<path fill=\"#f3ead0\" d=\"M2 13l5-6h10l5 6c-3 5-6 7-10 7S5 18 2 13z\"/><circle cx=\"12\" cy=\"13\" r=\"3\" fill=\"#14171c\"/>"
        }
        Badge::Vigilance => {
            "<path fill=\"#f3ead0\" d=\"M2 12C6 6 9 4 12 4s6 2 10 8c-4 6-7 8-10 8s-6-2-10-8z\"/><circle cx=\"12\" cy=\"12\" r=\"4\" fill=\"#14171c\"/><path stroke=\"#f3ead0\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" fill=\"none\" d=\"M9.5 12l2 2 3.5-4\"/>"
        }
    };
    format!("<g transform=\"translate({x} {y}) scale({scale})\">{inner}</g>")
}

// no test_usage necessary
