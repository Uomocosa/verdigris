pub fn channel_url(handle: &str) -> String {
    format!(
        "https://www.youtube.com/@{}/shorts",
        handle.strip_prefix('@').unwrap_or(handle)
    )
}

#[cfg(test)]
mod tests {
    use super::channel_url;

    #[test]
    fn test_usage() {
        assert_eq!(
            channel_url("@attackoncardboard"),
            "https://www.youtube.com/@attackoncardboard/shorts"
        );
    }
}
