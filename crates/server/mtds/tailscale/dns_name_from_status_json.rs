pub fn dns_name_from_status_json(json: &str) -> Option<String> {
    let self_at = json.find("\"Self\"")?;
    let after_self = json.get(self_at..)?;
    let name_at = after_self.find("\"DNSName\"")?;
    let after_name = after_self.get(name_at..)?;
    let colon_at = after_name.find(':')?;
    let after_colon = after_name.get(colon_at..)?;
    let open_at = after_colon.find('"')?;
    let value = after_colon.get(open_at.saturating_add(1)..)?;
    let close_at = value.find('"')?;
    let name = value.get(..close_at)?;
    let trimmed = name.strip_suffix('.').unwrap_or(name);
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::dns_name_from_status_json;

    #[test]
    fn test_usage() {
        let sample = "{\"Version\":\"1.90.0\",\"Self\":{\"ID\":\"n123\",\"PublicKey\":\"k\",\"HostName\":\"uomocosa-desktop\",\"DNSName\":\"uomocosa-desktop.tail4e4f92.ts.net.\",\"OS\":\"linux\"},\"Peer\":{\"nodekey:x\":{\"DNSName\":\"peer.example.ts.net.\"}}}";
        assert_eq!(
            dns_name_from_status_json(sample).as_deref(),
            Some("uomocosa-desktop.tail4e4f92.ts.net")
        );
        assert_eq!(dns_name_from_status_json("{}"), None);
        assert_eq!(dns_name_from_status_json("no json here"), None);
    }
}
