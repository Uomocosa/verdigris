use crate::full;
use crate::{CardFace, Change, Pictures};

pub fn plate_svg(face: &CardFace) -> String {
    let colors = full::FrameColors::for_frame(face.frame);
    face.power_toughness.as_ref().map_or_else(String::new, |pt| {
        let words = CardFace::escape_text(&pt.words);
        let fill = CardFace::changed_color(pt.change);
        let strike = if pt.change == Change::Lost {
            "line-through"
        } else {
            "none"
        };
        let mut size = full::constants::PT_TEXT_SIZE;
        let options = CardFace::svg_options(&Pictures::default(), None);
        let pt_chars =
            f32::from(u16::try_from(pt.words.chars().count()).unwrap_or(u16::MAX));
        let pt_estimate = pt_chars * size * 0.55;
        if pt_estimate > full::constants::PT_MAX_TEXT_WIDTH
            && let Some((width, _height)) =
                CardFace::measure_text(&pt.words, size, 600, "STIX Two Text", &options)
            && width > full::constants::PT_MAX_TEXT_WIDTH
        {
            size = (size * full::constants::PT_MAX_TEXT_WIDTH / width)
                .max(full::constants::PT_MIN_TEXT_SIZE);
        }
        format!(
            "<defs><filter id=\"pt-shadow\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"2.6\"/></filter><filter id=\"pt-soft\" x=\"-10%\" y=\"-10%\" width=\"120%\" height=\"120%\"><feGaussianBlur stdDeviation=\"0.55\"/></filter><clipPath id=\"pt-clip\"><path d=\"M590 928.3H691.5Q703.5 955 691.5 981.5H590Q576 955 590 928.3Z\"/></clipPath></defs><path d=\"M583 926H690V987H583Q567 956 583 926Z\" fill=\"#000000\" opacity=\"0.75\" filter=\"url(#pt-shadow)\"/><path d=\"M588 923.3H694Q712 953.7 694 984.2H588Q571.5 953.7 588 923.3Z\" fill=\"{}\" stroke=\"#000000\" stroke-opacity=\"0.4\" stroke-width=\"0.8\"/><g clip-path=\"url(#pt-clip)\"><rect x=\"575\" y=\"925\" width=\"130\" height=\"60\" fill=\"{}\"/><g filter=\"url(#pt-soft)\"><path d=\"M578 926H592Q579 955 592 984H578Z\" fill=\"{}\" opacity=\"0.55\"/><path d=\"M580 984L592 974H688L700 984Z\" fill=\"{}\"/><path d=\"M586 926H704V984H694L688 976Q697.5 955 687.5 933.7H591Z\" fill=\"{}\"/></g></g><text x=\"640\" y=\"{}\" text-anchor=\"middle\" font-family=\"STIX Two Text\" font-size=\"{size}\" font-weight=\"600\" font-variation-settings=\"'wght' 600\" fill=\"{fill}\" text-decoration=\"{strike}\">{words}</text>",
            colors.plate_rim,
            colors.plate_field,
            colors.plate_light,
            colors.plate_light,
            colors.plate_dark,
            full::constants::PT_BASELINE_Y,
        )
    })
}

// no test_usage necessary
