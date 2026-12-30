use crate::layout;

pub fn point(
    layout: &layout::BoardLayout,
    design_x: f32,
    design_y: f32,
    horizontal: layout::HorizontalAnchor,
    vertical: layout::VerticalAnchor,
) -> layout::Point {
    let scale = layout.scale;
    let (design_w, design_h) = match layout.orientation {
        layout::Orientation::Landscape => (layout::DESIGN_WIDTH, layout::DESIGN_HEIGHT),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_DESIGN_WIDTH,
            layout::PORTRAIT_DESIGN_HEIGHT,
        ),
    };
    let design_width = design_w * scale;
    let design_height = design_h * scale;
    let offset_x = match horizontal {
        layout::HorizontalAnchor::Left => 0.0,
        layout::HorizontalAnchor::Centre => (layout.viewport_width - design_width) * 0.5,
        layout::HorizontalAnchor::Right => layout.viewport_width - design_width,
    };
    let offset_y = match vertical {
        layout::VerticalAnchor::Top => 0.0,
        layout::VerticalAnchor::Centre => (layout.viewport_height - design_height) * 0.5,
        layout::VerticalAnchor::Bottom => layout.viewport_height - design_height,
    };
    layout::Point {
        x: design_x.mul_add(scale, offset_x),
        y: design_y.mul_add(scale, offset_y),
    }
}

#[cfg(test)]
mod tests {
    use super::point;
    use crate::layout::{BoardLayout, HorizontalAnchor, Point, VerticalAnchor};

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(
            point(
                &layout,
                640.0,
                301.0,
                HorizontalAnchor::Centre,
                VerticalAnchor::Centre
            ),
            Point { x: 640.0, y: 301.0 }
        );
    }

    #[test]
    fn anchors_keep_their_edge_distance_in_a_wider_window() {
        let layout = BoardLayout::from_viewport(2560.0, 1080.0);
        let left_top = point(
            &layout,
            44.0,
            24.0,
            HorizontalAnchor::Left,
            VerticalAnchor::Top,
        );
        assert!((left_top.x - 59.4).abs() < 0.01);
        assert!((left_top.y - 32.4).abs() < 0.01);
        let centre = point(
            &layout,
            640.0,
            24.0,
            HorizontalAnchor::Centre,
            VerticalAnchor::Top,
        );
        assert_eq!(centre.x, 1280.0);
        let right_bottom = point(
            &layout,
            1256.0,
            776.0,
            HorizontalAnchor::Right,
            VerticalAnchor::Bottom,
        );
        assert!((right_bottom.x - (2560.0 - 32.4)).abs() < 0.01);
        assert_eq!(right_bottom.y, 1080.0 - 32.4);
    }

    #[test]
    fn portrait_anchors_spare_height_to_the_middle() {
        let layout = BoardLayout::from_viewport(720.0, 1600.0);
        let own = point(
            &layout,
            400.0,
            1022.0,
            HorizontalAnchor::Centre,
            VerticalAnchor::Bottom,
        );
        assert!(
            (own.y - 1022.0_f32.mul_add(0.9, 448.0)).abs() < 0.01,
            "{}",
            own.y
        );
        let opponent = point(
            &layout,
            400.0,
            46.0,
            HorizontalAnchor::Centre,
            VerticalAnchor::Top,
        );
        assert!((opponent.y - 41.4).abs() < 0.01);
        assert_eq!(own.x, 360.0);
    }

    #[test]
    fn own_parts_keep_their_distance_to_the_bottom_in_a_taller_window() {
        let layout = BoardLayout::from_viewport(1024.0, 768.0);
        let own = point(
            &layout,
            640.0,
            682.0,
            HorizontalAnchor::Centre,
            VerticalAnchor::Bottom,
        );
        assert!((own.y - 118.0_f32.mul_add(-0.8, 768.0)).abs() < 0.01);
        let opponent = point(
            &layout,
            640.0,
            24.0,
            HorizontalAnchor::Centre,
            VerticalAnchor::Top,
        );
        assert!((opponent.y - 19.2).abs() < 0.01);
    }
}
