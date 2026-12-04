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
    use crate::cards;
    use crate::layout;
    use crate::testing::{CardPreviewState, card_snapshot_for_preview};

    use super::FieldTilePicture;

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
