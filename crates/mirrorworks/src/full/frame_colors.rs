use crate::Frame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameColors {
    pub field: &'static str,
    pub line: &'static str,
    pub bar_top: &'static str,
    pub bar_bottom: &'static str,
    pub text_box: &'static str,
    pub noise_frequency_x: f32,
    pub noise_frequency_y: f32,
    pub noise_seed: u32,
    pub noise_opacity: f32,
    pub plate_rim: &'static str,
    pub plate_field: &'static str,
    pub plate_dark: &'static str,
    pub plate_light: &'static str,
}

impl FrameColors {
    #[must_use]
    pub const fn for_frame(frame: Frame) -> Self {
        match frame {
            Frame::White => Self::white(),
            Frame::Blue => Self::blue(),
            Frame::Black => Self::black(),
            Frame::Red => Self::red(),
            Frame::Green => Self::green(),
            Frame::Gold => Self::gold(),
            Frame::Artifact => Self::artifact(),
            Frame::Land => Self::land(),
        }
    }

    pub(crate) const fn green() -> Self {
        Self {
            field: "#2f7a4d",
            line: "#0d6b3b",
            bar_top: "#e9f1ec",
            bar_bottom: "#c3d6cb",
            text_box: "#dbe8e0",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 4,
            noise_opacity: 0.5,
            plate_rim: "#cddfd6",
            plate_field: "#bccfc6",
            plate_dark: "#4b514d",
            plate_light: "#e2ece7",
        }
    }

    pub(crate) const fn blue() -> Self {
        Self {
            field: "#1c7fc0",
            line: "#0f629f",
            bar_top: "#d5ebf8",
            bar_bottom: "#a4cfea",
            text_box: "#dcecf7",
            noise_frequency_x: 0.006,
            noise_frequency_y: 0.035,
            noise_seed: 9,
            noise_opacity: 0.55,
            plate_rim: "#b4dbea",
            plate_field: "#98cbe2",
            plate_dark: "#28373f",
            plate_light: "#d9e8f2",
        }
    }

    pub(crate) const fn black() -> Self {
        Self {
            field: "#393437",
            line: "#1d1a1c",
            bar_top: "#dcd8d8",
            bar_bottom: "#b3adae",
            text_box: "#d9d5d5",
            noise_frequency_x: 0.03,
            noise_frequency_y: 0.05,
            noise_seed: 3,
            noise_opacity: 0.28,
            plate_rim: "#cbc6c6",
            plate_field: "#b5afb0",
            plate_dark: "#383434",
            plate_light: "#e4e0e0",
        }
    }

    pub(crate) const fn white() -> Self {
        Self {
            field: "#f3ecd6",
            line: "#7d7560",
            bar_top: "#fffdf4",
            bar_bottom: "#e2dac3",
            text_box: "#f7f1dd",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 4,
            noise_opacity: 0.35,
            plate_rim: "#fffdf4",
            plate_field: "#e2dac3",
            plate_dark: "#7d7560",
            plate_light: "#fffdf4",
        }
    }

    pub(crate) const fn red() -> Self {
        Self {
            field: "#c64a32",
            line: "#66180d",
            bar_top: "#fbe4d8",
            bar_bottom: "#eab9a4",
            text_box: "#f7e3d8",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 4,
            noise_opacity: 0.5,
            plate_rim: "#fbe4d8",
            plate_field: "#eab9a4",
            plate_dark: "#66180d",
            plate_light: "#fbe4d8",
        }
    }

    pub(crate) const fn gold() -> Self {
        Self {
            field: "#d9b45e",
            line: "#6b4d10",
            bar_top: "#fbf1cf",
            bar_bottom: "#e4cf8f",
            text_box: "#f7ecd0",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 4,
            noise_opacity: 0.5,
            plate_rim: "#fbf1cf",
            plate_field: "#e4cf8f",
            plate_dark: "#6b4d10",
            plate_light: "#fbf1cf",
        }
    }

    pub(crate) const fn artifact() -> Self {
        Self {
            field: "#9aa7b1",
            line: "#414b52",
            bar_top: "#edf2f4",
            bar_bottom: "#c3ced4",
            text_box: "#e2e8eb",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 4,
            noise_opacity: 0.5,
            plate_rim: "#edf2f4",
            plate_field: "#c3ced4",
            plate_dark: "#414b52",
            plate_light: "#edf2f4",
        }
    }

    pub(crate) const fn land() -> Self {
        Self {
            field: "#b08d57",
            line: "#5f4a26",
            bar_top: "#f3e9d2",
            bar_bottom: "#d8c49c",
            text_box: "#efe3c8",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 4,
            noise_opacity: 0.5,
            plate_rim: "#f3e9d2",
            plate_field: "#d8c49c",
            plate_dark: "#5f4a26",
            plate_light: "#f3e9d2",
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Frame;

    use super::FrameColors;

    #[test]
    fn test_usage() {
        let green = FrameColors::for_frame(Frame::Green);
        assert_eq!(green.field, "#2f7a4d");
        assert_eq!(green.line, "#0d6b3b");
        assert_eq!(green.bar_top, "#e9f1ec");
        assert_eq!(green.text_box, "#dbe8e0");
        assert_eq!(green.plate_rim, "#cddfd6");
        let blue = FrameColors::for_frame(Frame::Blue);
        assert_eq!(blue.field, "#1c7fc0");
        assert_ne!(blue.field, green.field);
    }
}
