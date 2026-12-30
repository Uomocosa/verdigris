use crate::full;
use crate::{CardFace, Change};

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
        format!(
            "<path d=\"M588 923.3H694Q712 953.7 694 984.2H588Q571.5 953.7 588 923.3Z\" fill=\"{}\" stroke=\"#000000\" stroke-opacity=\"0.4\" stroke-width=\"0.8\"/><path d=\"M590 928.3H691.5Q703.5 955 691.5 981.5H590Q576 955 590 928.3Z\" fill=\"{}\" opacity=\"0.85\"/><path d=\"M578 926H592Q579 955 592 984H578Z\" fill=\"{}\" opacity=\"0.55\"/><text x=\"640\" y=\"{}\" text-anchor=\"middle\" font-family=\"STIX Two Text\" font-size=\"{}\" font-weight=\"600\" font-variation-settings=\"'wght' 600\" fill=\"{fill}\" text-decoration=\"{strike}\">{words}</text>",
            colors.plate_rim,
            colors.plate_field,
            colors.plate_light,
            full::constants::PT_BASELINE_Y,
            full::constants::PT_TEXT_SIZE
        )
    })
}

// no test_usage necessary
