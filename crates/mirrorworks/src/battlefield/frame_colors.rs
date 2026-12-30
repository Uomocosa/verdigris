use crate::Frame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameColors {
    pub frame_top: &'static str,
    pub frame_bottom: &'static str,
    pub bar_top: &'static str,
    pub bar_bottom: &'static str,
    pub line: &'static str,
    pub noise_frequency_x: f32,
    pub noise_frequency_y: f32,
    pub noise_seed: u32,
    pub noise_opacity: f32,
}

impl FrameColors {
    #[must_use]
    pub const fn for_frame(frame: Frame) -> Self {
        match frame {
            Frame::White => Self {
                frame_top: "#f3ecd6",
                frame_bottom: "#cfc4a4",
                bar_top: "#fffdf4",
                bar_bottom: "#e2dac3",
                line: "#7d7560",
                noise_frequency_x: 0.1,
                noise_frequency_y: 0.1,
                noise_seed: 4,
                noise_opacity: 0.35,
            },
            Frame::Blue => Self {
                frame_top: "#2f86c9",
                frame_bottom: "#0f4f8a",
                bar_top: "#e3f0fa",
                bar_bottom: "#b4d0e6",
                line: "#0c3a66",
                noise_frequency_x: 0.01,
                noise_frequency_y: 0.05,
                noise_seed: 9,
                noise_opacity: 0.5,
            },
            Frame::Black => Self {
                frame_top: "#5c5560",
                frame_bottom: "#2c2830",
                bar_top: "#dcd6d8",
                bar_bottom: "#b0a8ac",
                line: "#1a171c",
                noise_frequency_x: 0.04,
                noise_frequency_y: 0.06,
                noise_seed: 3,
                noise_opacity: 0.3,
            },
            Frame::Red => Self {
                frame_top: "#d9573a",
                frame_bottom: "#97291a",
                bar_top: "#fbe4d8",
                bar_bottom: "#eab9a4",
                line: "#66180d",
                noise_frequency_x: 0.1,
                noise_frequency_y: 0.1,
                noise_seed: 4,
                noise_opacity: 0.5,
            },
            Frame::Green => Self {
                frame_top: "#3f9160",
                frame_bottom: "#175636",
                bar_top: "#e6f1e4",
                bar_bottom: "#b9d3b9",
                line: "#0e3d25",
                noise_frequency_x: 0.1,
                noise_frequency_y: 0.1,
                noise_seed: 4,
                noise_opacity: 0.5,
            },
            Frame::Gold => Self {
                frame_top: "#e0bf62",
                frame_bottom: "#a47c26",
                bar_top: "#fbf1cf",
                bar_bottom: "#e4cf8f",
                line: "#6b4d10",
                noise_frequency_x: 0.1,
                noise_frequency_y: 0.1,
                noise_seed: 4,
                noise_opacity: 0.5,
            },
            Frame::Artifact => Self {
                frame_top: "#b4bfc6",
                frame_bottom: "#76838c",
                bar_top: "#edf2f4",
                bar_bottom: "#c3ced4",
                line: "#414b52",
                noise_frequency_x: 0.1,
                noise_frequency_y: 0.1,
                noise_seed: 4,
                noise_opacity: 0.5,
            },
            Frame::Land => Self {
                frame_top: "#cabf94",
                frame_bottom: "#8d8059",
                bar_top: "#f4f2e2",
                bar_bottom: "#d4ceb2",
                line: "#564c31",
                noise_frequency_x: 0.1,
                noise_frequency_y: 0.1,
                noise_seed: 4,
                noise_opacity: 0.5,
            },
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
        assert_eq!(green.frame_top, "#3f9160");
        assert_eq!(green.frame_bottom, "#175636");
        assert_eq!(green.bar_top, "#e6f1e4");
        assert_eq!(green.line, "#0e3d25");
        assert_ne!(
            FrameColors::for_frame(Frame::Blue).frame_top,
            green.frame_top
        );
        let land = FrameColors::for_frame(Frame::Land);
        assert_eq!(land.frame_top, "#cabf94");
        assert_eq!(land.frame_bottom, "#8d8059");
        assert_eq!(land.bar_top, "#f4f2e2");
        assert_eq!(land.bar_bottom, "#d4ceb2");
        assert_eq!(land.line, "#564c31");
    }
}
