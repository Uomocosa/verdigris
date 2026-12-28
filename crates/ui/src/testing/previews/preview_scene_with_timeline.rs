use lele_gpui_preview::scene::{GpuiScene, GpuiTimeline};
use lele_preview_core::scene::Kind;

use crate::testing::{PreviewCardTap, PreviewElement, preview_scene};

#[must_use]
pub fn preview_scene_with_timeline(
    name: &str,
    kind: Kind,
    elements: Vec<PreviewElement>,
    timeline: GpuiTimeline,
) -> GpuiScene {
    PreviewCardTap::set(false);
    let mut scene = preview_scene(name, kind, elements);
    scene.timeline = Some(timeline);
    scene
}

#[cfg(test)]
mod tests {
    use lele_gpui_preview::scene::GpuiTimeline;
    use lele_preview_core::scene::Kind;

    use crate::testing::PreviewCardTap;

    use super::preview_scene_with_timeline;

    #[test]
    fn test_usage() {
        let scene = preview_scene_with_timeline(
            "probe",
            Kind::Component,
            Vec::new(),
            GpuiTimeline {
                label: "tap".to_owned(),
                frames: 3,
                fps: 30,
                apply: PreviewCardTap::apply,
            },
        );
        assert_eq!(scene.timeline.expect("timeline").frames, 3);
    }
}
