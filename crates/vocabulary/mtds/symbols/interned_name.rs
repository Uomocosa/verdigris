use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::OnceLock;

pub fn interned_name(name: &str) -> &'static str {
    static NAMES: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let names = NAMES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut held = names.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(interned) = held.get(name) {
        return interned;
    }
    let interned: &'static str = Box::leak(name.to_owned().into_boxed_str());
    held.insert(name.to_owned(), interned);
    interned
}

#[cfg(test)]
mod tests {
    use crate::datalog::Symbols;

    use super::interned_name;

    #[test]
    fn test_usage() {
        assert_eq!(interned_name("Lore Weaver"), "Lore Weaver");
        assert!(std::ptr::eq(
            interned_name("Lore Weaver"),
            Symbols::interned_name("Lore Weaver")
        ));
    }
}
