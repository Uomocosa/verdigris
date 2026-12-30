use crate::logic;

#[must_use]
pub fn put<A: logic::PutArg>(object: A) -> A::Builder {
    object.into_put()
}
