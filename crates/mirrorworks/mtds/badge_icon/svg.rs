use crate::Badge;

pub fn svg(badge: Badge, x: f32, y: f32, size: f32) -> String {
    let scale = size / 24.0;
    let inner = match badge {
        Badge::Flying => {
            "<path fill=\"#f3ead0\" d=\"M3 19C2 11 7 4 22 3C21 7 18 9 14 9.4C16.4 10 18 10 19.6 9.6C18 13 15 14 11.4 13.8C13 14.6 14.6 14.8 16 14.6C13.6 18 9 18 6.4 17C5.4 17.6 5 19 5 21Z\"/>"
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
            "<path fill=\"#f3ead0\" d=\"M12 22C8 22 6.6 19.2 7.4 16.6C8 14.6 9.6 13.4 12 13.4C14.4 13.4 16 14.6 16.6 16.6C17.4 19.2 16 22 12 22Z\"/><path fill=\"#f3ead0\" d=\"M12 1.5C14 4.5 14.6 8.6 13.6 12H10.4C9.4 8.6 10 4.5 12 1.5ZM3 5.2C6 6.6 8 9.4 8.6 12.8L6.4 15C3.6 12.8 2.2 9 3 5.2ZM21 5.2C18 6.6 16 9.4 15.4 12.8L17.6 15C20.4 12.8 21.8 9 21 5.2Z\"/>"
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
            "<path fill=\"#f3ead0\" d=\"M2.5 2C3 6 5 7.6 7.6 7.2C10 6.4 14 6.4 16.4 7.2C19 7.6 21 6 21.5 2C23 7 21.6 10.4 19.4 12C19.4 17 16 20.4 12 22.5C8 20.4 4.6 17 4.6 12C2.4 10.4 1 7 2.5 2Z\"/><path fill=\"#14171c\" d=\"M6.6 11L11 13.4C10.4 15.4 7.4 15.2 6.6 11ZM17.4 11L13 13.4C13.6 15.4 16.6 15.2 17.4 11Z\"/>"
        }
        Badge::Vigilance => {
            "<path fill=\"#f3ead0\" d=\"M1.5 12C5.5 6.4 8.6 4.6 12 4.6S18.5 6.4 22.5 12C18.5 17.6 15.4 19.4 12 19.4S5.5 17.6 1.5 12Z\"/><circle cx=\"12\" cy=\"12\" r=\"4.8\" fill=\"#14171c\"/><circle cx=\"12\" cy=\"12\" r=\"2\" fill=\"#f3ead0\"/>"
        }
    };
    format!("<g transform=\"translate({x} {y}) scale({scale})\">{inner}</g>")
}

// no test_usage necessary
