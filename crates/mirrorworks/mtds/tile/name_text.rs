use crate::battlefield;
use crate::{CardFace, Pictures};

pub fn name_text(face: &CardFace, pictures: &Pictures, available: f32) -> (String, f32) {
    let mut name_size = if face.name.chars().count() > battlefield::constants::NAME_LONG_OVER {
        battlefield::constants::NAME_TEXT_SIZE_LONG
    } else {
        battlefield::constants::NAME_TEXT_SIZE
    };
    let mut text = face.name.clone();
    let estimate =
        f32::from(u16::try_from(face.name.chars().count()).unwrap_or(u16::MAX)) * name_size * 0.58;
    if estimate <= available {
        return (text, name_size);
    }
    let options = CardFace::svg_options(pictures, None);
    for _ in 0..8 {
        let Some((width, _height)) =
            CardFace::measure_text(&text, name_size, 800, "Alegreya", &options)
        else {
            break;
        };
        if width <= available || name_size <= battlefield::constants::NAME_TEXT_SIZE_MIN {
            break;
        }
        name_size = (name_size * available / width).max(battlefield::constants::NAME_TEXT_SIZE_MIN);
    }
    while text.chars().count() > 1 {
        let Some((width, _height)) =
            CardFace::measure_text(&text, name_size, 800, "Alegreya", &options)
        else {
            break;
        };
        if width <= available {
            break;
        }
        let keep = text.chars().count().saturating_sub(2);
        text = text.chars().take(keep).collect();
        text.push('\u{2026}');
    }
    (text, name_size)
}

// no test_usage necessary
