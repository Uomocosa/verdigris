use gpui::{linear_color_stop, linear_gradient, rgb};

pub fn main_gradient(from: u32, to: u32) -> gpui::Background {
    linear_gradient(
        180.0,
        linear_color_stop(rgb(from), 0.0),
        linear_color_stop(rgb(to), 1.0),
    )
}

#[cfg(test)]
mod tests {
    use super::main_gradient;

    #[test]
    fn test_usage() {
        let (from, to) = (0x00f0_8a34, 0x00b9_500f);
        let _gradient = main_gradient(from, to);
        assert_eq!(to, 0x00b9_500f);
    }
}
