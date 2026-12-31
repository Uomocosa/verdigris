#[cfg(not(target_family = "wasm"))]
pub fn status_json() -> Option<String> {
    let output =
        std::process::Command::new("tailscale").args(["status", "--json"]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

#[cfg(target_family = "wasm")]
pub fn status_json() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::status_json;

    #[test]
    fn test_usage() {
        let json = status_json();
        assert!(json.is_none() || json.as_deref().is_some_and(|text| text.contains("\"Self\"")));
    }
}
