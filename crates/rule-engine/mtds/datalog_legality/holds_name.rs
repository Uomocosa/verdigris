use std::sync::Mutex;
use std::sync::PoisonError;

use frogmyr::Rel;

use crate::legality;

pub fn holds_name(index: usize) -> Rel {
    let cache = legality::HOLDS_CACHE.get_or_init(|| Mutex::new(Vec::new()));
    let mut guarded = cache.lock().unwrap_or_else(PoisonError::into_inner);
    while guarded.len() <= index {
        let next = guarded.len();
        let leaked: &'static str = Box::leak(format!("holds_{next}").into_boxed_str());
        guarded.push(leaked);
    }
    guarded.get(index).copied().map_or_else(
        || {
            drop(guarded);
            holds_name(index)
        },
        Rel,
    )
}

#[cfg(test)]
mod tests {
    use super::holds_name;

    #[test]
    fn test_usage() {
        let zeroth = holds_name(0);
        assert_eq!(*zeroth, "holds_0");
        assert_eq!(holds_name(0), zeroth);
        let fifth_a = *holds_name(5);
        let fifth_b = *holds_name(5);
        assert!(std::ptr::eq(fifth_a, fifth_b));
    }
}
