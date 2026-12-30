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
            field: "#dad2aa",
            line: "#858886",
            bar_top: "#fafbf5",
            bar_bottom: "#f0efe9",
            text_box: "#f1f2ea",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 12,
            noise_opacity: 0.45,
            plate_rim: "#f3f3ec",
            plate_field: "#ebeade",
            plate_dark: "#56524b",
            plate_light: "#f5f3e8",
        }
    }

    pub(crate) const fn red() -> Self {
        Self {
            field: "#b24330",
            line: "#572716",
            bar_top: "#fbe2df",
            bar_bottom: "#eec8b5",
            text_box: "#f5e9e6",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 13,
            noise_opacity: 0.45,
            plate_rim: "#f8eae7",
            plate_field: "#f6d9be",
            plate_dark: "#765a56",
            plate_light: "#f6dfc8",
        }
    }

    pub(crate) const fn gold() -> Self {
        Self {
            field: "#cdb162",
            line: "#553526",
            bar_top: "#e1cca2",
            bar_bottom: "#cdb47b",
            text_box: "#f4eacf",
            noise_frequency_x: 0.06,
            noise_frequency_y: 0.06,
            noise_seed: 14,
            noise_opacity: 0.45,
            plate_rim: "#d9c8a7",
            plate_field: "#bca467",
            plate_dark: "#a89651",
            plate_light: "#ceba90",
        }
    }

    pub(crate) const fn artifact() -> Self {
        Self {
            field: "#99a7ba",
            line: "#676c72",
            bar_top: "#dfe7eb",
            bar_bottom: "#cfd7e1",
            text_box: "#d5deed",
            noise_frequency_x: 0.075,
            noise_frequency_y: 0.075,
            noise_seed: 15,
            noise_opacity: 0.4,
            plate_rim: "#d1ddea",
            plate_field: "#bdc3d8",
            plate_dark: "#46484f",
            plate_light: "#dae5ee",
        }
    }

    pub(crate) const fn land() -> Self {
        Self {
            field: "#aa8c75",
            line: "#6b635c",
            bar_top: "#ece6e0",
            bar_bottom: "#ccc6c3",
            text_box: "#cdc9c6",
            noise_frequency_x: 0.03,
            noise_frequency_y: 0.05,
            noise_seed: 16,
            noise_opacity: 0.3,
            plate_rim: "#cdc9c6",
            plate_field: "#ccc6c3",
            plate_dark: "#6b635c",
            plate_light: "#ece6e0",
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
        let white = FrameColors::for_frame(Frame::White);
        assert_eq!(white.field, "#dad2aa");
        assert_eq!(white.line, "#858886");
        assert_eq!(white.plate_dark, "#56524b");
        let land = FrameColors::for_frame(Frame::Land);
        assert_eq!(land.field, "#aa8c75");
        assert_eq!(land.text_box, "#cdc9c6");
    }
}
