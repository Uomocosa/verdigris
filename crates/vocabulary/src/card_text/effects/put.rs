use crate::logic;

#[must_use]
pub fn put(object: impl Into<logic::PutObject>) -> logic::PutEffect {
    logic::PutEffect {
        object: object.into(),
        from: None,
        tapped: false,
        enters_face: None,
        attacking: None,
        library_position: None,
    }
}
