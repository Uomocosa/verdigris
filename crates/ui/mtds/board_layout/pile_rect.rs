use crate::layout;

pub fn pile_rect(
    layout: &layout::BoardLayout,
    is_opponent: bool,
    is_graveyard: bool,
) -> layout::Rect {
    let (opp_x, opp_y, own_x, own_y) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::OPPONENT_LIBRARY_X,
            layout::OPPONENT_PILES_Y,
            layout::OWN_LIBRARY_X,
            layout::OWN_PILES_Y,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_OPPONENT_LIBRARY_X,
            layout::PORTRAIT_OPPONENT_PILES_Y,
            layout::PORTRAIT_OWN_LIBRARY_X,
            layout::PORTRAIT_OWN_PILES_Y,
        ),
    };
    let (design_x, design_y, horizontal, vertical) = if is_opponent {
        (
            opp_x,
            opp_y,
            layout::HorizontalAnchor::Right,
            layout::VerticalAnchor::Top,
        )
    } else {
        (
            own_x,
            own_y,
            layout::HorizontalAnchor::Left,
            layout::VerticalAnchor::Bottom,
        )
    };
    let design_x = if is_graveyard {
        design_x + layout::PILE_SPACING
    } else {
        design_x
    };
    let placed_point = layout.point(design_x, design_y, horizontal, vertical);
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: layout::PILE_CARD_WIDTH * layout.scale,
        height: layout::PILE_CARD_HEIGHT * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::pile_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let library = pile_rect(&layout, false, false);
        assert_eq!(
            (library.x, library.y, library.width, library.height),
            (32.0, 676.0, 64.0, 90.0)
        );
        let graveyard = pile_rect(&layout, false, true);
        assert_eq!(graveyard.x, 112.0);
        let opponent_library = pile_rect(&layout, true, false);
        assert_eq!((opponent_library.x, opponent_library.y), (1098.0, 30.0));
        assert_eq!(pile_rect(&layout, true, true).x, 1178.0);
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(
            (
                pile_rect(&portrait, true, false).x,
                pile_rect(&portrait, true, false).y
            ),
            (628.0, 40.0)
        );
        assert_eq!(pile_rect(&portrait, true, true).x, 708.0);
        assert_eq!(
            (
                pile_rect(&portrait, false, false).x,
                pile_rect(&portrait, false, false).y
            ),
            (32.0, 898.0)
        );
        assert_eq!(pile_rect(&portrait, false, true).x, 112.0);
    }
}
