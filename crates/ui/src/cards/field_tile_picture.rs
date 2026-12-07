use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::cards;

#[derive(IntoElement)]
pub struct FieldTilePicture {
    pub face: cards::FieldTileFace,
    pub degrees: f32,
    pub width: f32,
    pub height: f32,
}

#[atomic_delegates]
impl RenderOnce for FieldTilePicture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::cards;
    use crate::layout;
    use crate::testing::{self, CardPreviewState, PreviewElement, card_snapshot_for_preview};

    use super::FieldTilePicture;

    #[test]
    fn field_tile_picture_ui_png_preview() {
        let config = testing::preview_config(600, 240);
        let width = layout::PREFERRED_FIELD_TILE_WIDTH;
        let height = layout::PREFERRED_FIELD_TILE_HEIGHT;
        let face = cards::FieldTileFace::from(&card_snapshot_for_preview(
            CardPreviewState::UntappedGrizzlyBears,
        ));
        let elements: Vec<PreviewElement> = [0.0_f32, 40.0]
            .into_iter()
            .map(|degrees| {
                let face = face.clone();
                PreviewElement {
                    label: format!("drawn {degrees} degrees"),
                    build: Box::new(move |_cx: &mut App| {
                        FieldTilePicture {
                            face: face.clone(),
                            degrees,
                            width,
                            height,
                        }
                        .into_any_element()
                    }),
                }
            })
            .collect();
        testing::preview_scene("field_tile_picture", Kind::Component, elements)
            .run(&config)
            .expect("field tile picture PNG previews");
    }

    #[test]
    fn test_usage() {
        let view = FieldTilePicture {
            face: cards::FieldTileFace::from(&card_snapshot_for_preview(
                CardPreviewState::UntappedGrizzlyBears,
            )),
            degrees: 40.0,
            width: layout::PREFERRED_FIELD_TILE_WIDTH,
            height: layout::PREFERRED_FIELD_TILE_HEIGHT,
        };
        assert_eq!(view.degrees, 40.0);
        assert_eq!(view.face.name, "Grizzly Bears");
    }
}
