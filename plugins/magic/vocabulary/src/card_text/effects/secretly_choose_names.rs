use crate::logic;

#[must_use]
pub const fn secretly_choose_names(count: u32) -> logic::SecretlyChosenNames {
    logic::SecretlyChosenNames {
        count,
        when_put_into: None,
        face_down: false,
    }
}
