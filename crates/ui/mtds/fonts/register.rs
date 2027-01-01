use std::borrow::Cow;

use gpui::App;

const ALEGREYA: &[u8] = include_bytes!("../../assets/fonts/Alegreya-ExtraBold.ttf");
const CINZEL: &[u8] = include_bytes!("../../assets/fonts/Cinzel-Bold.ttf");
const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");

pub fn register(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(ALEGREYA),
        Cow::Borrowed(CINZEL),
        Cow::Borrowed(INTER),
    ];
    let _ = cx.text_system().add_fonts(fonts);
}

// no test_usage necessary
