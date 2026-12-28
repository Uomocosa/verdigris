use lele_gpui_preview::scene::{GpuiScene, GpuiState};
use lele_preview_core::scene::Kind;

use crate::testing::{PreviewElement, PreviewHost, PreviewScene};

#[must_use]
pub fn preview_scene(name: &str, kind: Kind, elements: Vec<PreviewElement>) -> GpuiScene {
    let is_centered = kind == Kind::Component;
    let states = elements
        .iter()
        .map(|element| GpuiState {
            label: element.label.clone(),
            apply: PreviewHost::apply,
        })
        .collect();
    PreviewHost::prepare(PreviewScene {
        elements,
        is_centered,
    });
    GpuiScene {
        name: name.to_owned(),
        kind,
        build: PreviewHost::build,
        states,
        timeline: None,
    }
}

#[cfg(test)]
mod tests {
    use lele_preview_core::scene::Kind;

    use super::preview_scene;

    #[test]
    fn test_usage() {
        let scene = preview_scene("probe", Kind::Component, Vec::new());
        assert_eq!(scene.name, "probe");
        assert_eq!(scene.kind, Kind::Component);
        assert!(scene.states.is_empty());
    }
}
