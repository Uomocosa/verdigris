use crate::datalog;
use std::sync::atomic::Ordering;

const MAX_NEW_NAMES: usize = 32_768;
const MAX_NAME_LEN: usize = 128;

pub fn deserialize_name(name: String) -> Result<&'static str, String> {
    let mut held = datalog::Symbols::interned_names()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(interned) = held.get(name.as_str()) {
        return Ok(*interned);
    }
    if name.len() > MAX_NAME_LEN {
        return Err(format!(
            "a name of {} bytes is over the {} byte limit for names from bytes",
            name.len(),
            MAX_NAME_LEN
        ));
    }
    datalog::symbols::ACTIVE_NAME_BUDGET.with(|budget| {
        let mut budget = budget.borrow_mut();
        match budget.as_mut() {
            Some(left) if *left > 0 => {
                *left = left.saturating_sub(1);
                Ok(())
            }
            Some(_) => Err(String::from(
                "the name budget is spent: a plugin may not make the host keep new names for ever",
            )),
            None => Ok(()),
        }
    })?;
    if datalog::symbols::DESERIALIZED_NEW_NAMES.load(Ordering::Relaxed) >= MAX_NEW_NAMES {
        return Err(String::from(
            "the host has interned as many names from bytes as it may ever keep",
        ));
    }
    let interned: &'static str = Box::leak(name.clone().into_boxed_str());
    held.insert(name, interned);
    datalog::symbols::DESERIALIZED_NEW_NAMES.fetch_add(1, Ordering::Relaxed);
    drop(held);
    Ok(interned)
}

#[cfg(test)]
mod tests {
    use super::deserialize_name;

    #[test]
    fn test_usage() {
        let first =
            deserialize_name(String::from("cardbytes-deserialize-name-test/first")).unwrap();
        let again =
            deserialize_name(String::from("cardbytes-deserialize-name-test/first")).unwrap();
        assert!(std::ptr::eq(first, again));
        assert!(
            deserialize_name("y".repeat(129)).is_err(),
            "a new name over 128 bytes is refused"
        );
    }
}
