use crate::datalog;

pub fn interned_name(name: &str) -> &'static str {
    let mut held = datalog::Symbols::interned_names()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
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
