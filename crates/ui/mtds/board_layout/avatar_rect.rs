use crate::layout;

pub fn avatar_rect(layout: &layout::BoardLayout, is_opponent: bool) -> layout::Rect {
    let (design_x, opp_y, own_y) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::AVATAR_X,
            layout::OPPONENT_AVATAR_Y,
            layout::OWN_AVATAR_Y,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_AVATAR_X,
            layout::PORTRAIT_OPPONENT_AVATAR_Y,
            layout::PORTRAIT_OWN_AVATAR_Y,
        ),
    };
    let design_y = if is_opponent { opp_y } else { own_y };
    let vertical = if is_opponent {
        layout::VerticalAnchor::Top
    } else {
        layout::VerticalAnchor::Bottom
    };
    let placed_point = layout.point(
        design_x,
        design_y,
        layout::HorizontalAnchor::Centre,
        vertical,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: layout::AVATAR_SIZE_DESIGN * layout.scale,
        height: layout::AVATAR_SIZE_DESIGN * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::avatar_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let opponent = avatar_rect(&layout, true);
        assert_eq!(
            (opponent.x, opponent.y, opponent.width),
            (598.0, 30.0, 84.0)
        );
        let mine = avatar_rect(&layout, false);
        assert_eq!((mine.x, mine.y, mine.width), (598.0, 560.0, 84.0));
        assert_eq!(mine.y + 66.0 + 32.0, 658.0);
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let opponent = avatar_rect(&portrait, true);
        assert_eq!((opponent.x, opponent.y), (358.0, 40.0));
        let mine = avatar_rect(&portrait, false);
        assert_eq!((mine.x, mine.y), (358.0, 746.0));
    }
}
