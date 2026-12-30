use std::path::Path;

use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage as _, div, img, rgb,
};

use crate::BoardView;
use crate::constants;
use crate::layout;

pub fn mat(layout: &layout::BoardLayout) -> AnyElement {
    let path = BoardView::table_path(layout.viewport_width, layout.viewport_height);
    let table = BoardView::table_image(Path::new(path)).map_or_else(
        || div().absolute().inset_0().bg(rgb(constants::MAT_EDGE)).into_any_element(),
        |image| img(image).object_fit(ObjectFit::Cover).size_full().into_any_element(),
    );
    div().absolute().inset_0().child(table).child(BoardView::edge(layout)).into_any_element()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::BoardView;
    use crate::constants;
    use crate::layout;

    use super::mat;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        mat(&layout);
        assert!(layout.viewport_width > layout.viewport_height);
    }

    #[test]
    fn missing_table_file_falls_back_to_plain_stone() {
        assert_eq!(constants::MAT_EDGE, 0x004c_4f52);
        assert!(BoardView::table_image(Path::new("/nonexistent/table-landscape.jpg")).is_none());
    }
}
