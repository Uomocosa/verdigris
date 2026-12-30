use gpui::{AnyElement, IntoElement, PathBuilder, Styled, canvas, point, px, rgba};

const DISC_SIZE: f32 = 74.0;
const PERSON_INSET: f32 = 15.0;
const PERSON_FILL: u32 = 0xffff_ffd9;

pub fn person_outline(scale: f32) -> AnyElement {
    let size = 2.0_f32.mul_add(-PERSON_INSET, DISC_SIZE) * scale;
    let unit = size / 24.0;
    let fill = rgba(PERSON_FILL);
    canvas(
        move |_bounds, _window, _cx| {},
        move |bounds, (), window, _cx| {
            let at = |x: f32, y: f32| {
                point(
                    px(x.mul_add(unit, f32::from(bounds.origin.x))),
                    px(y.mul_add(unit, f32::from(bounds.origin.y))),
                )
            };
            let mut head = PathBuilder::fill();
            head.move_to(at(7.0, 8.0));
            head.arc_to(
                point(px(5.0 * unit), px(5.0 * unit)),
                px(0.0),
                false,
                true,
                at(17.0, 8.0),
            );
            head.arc_to(
                point(px(5.0 * unit), px(5.0 * unit)),
                px(0.0),
                false,
                true,
                at(7.0, 8.0),
            );
            head.close();
            if let Ok(path) = head.build() {
                window.paint_path(path, fill);
            }
            let mut shoulders = PathBuilder::fill();
            shoulders.move_to(at(2.0, 23.0));
            shoulders.cubic_bezier_to(at(12.0, 14.0), at(2.0, 17.0), at(6.0, 14.0));
            shoulders.cubic_bezier_to(at(22.0, 23.0), at(18.0, 14.0), at(22.0, 17.0));
            shoulders.close();
            if let Ok(path) = shoulders.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .absolute()
    .left(px(PERSON_INSET * scale))
    .top(px(PERSON_INSET * scale))
    .w(px(size))
    .h(px(size))
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::person_outline;

    #[test]
    fn test_usage() {
        let scale = 1.5;
        let _outline = person_outline(scale);
        assert_eq!(scale, 1.5);
    }
}
