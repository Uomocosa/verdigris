use derive_more::Deref;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Deref)]
pub struct DepthGuard(pub Rc<Cell<usize>>);

impl DepthGuard {
    pub const fn new(remaining: Rc<Cell<usize>>) -> Self {
        Self(remaining)
    }
}

#[rustfmt::skip]
impl Drop for DepthGuard {
    fn drop(&mut self) { self.set(self.get().saturating_add(1)); }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::DepthGuard;

    #[test]
    fn test_usage() {
        let remaining = Rc::new(Cell::new(0));
        let guard = DepthGuard::new(Rc::clone(&remaining));
        drop(guard);
        assert_eq!(
            remaining.get(),
            1,
            "dropping the guard gives the depth back"
        );
    }
}
