use std::process::Child;

use atomic_delegate_macros::atomic_delegates;

pub struct Tailscale;

#[atomic_delegates]
impl Tailscale {
    pub fn dns_name_from_status_json(json: &str) -> Option<String> {}

    pub fn status_json() -> Option<String> {}

    pub fn start_funnel() -> Option<Child> {}
}

#[cfg(test)]
mod tests {
    use super::Tailscale;

    #[test]
    fn test_usage() {
        let json = "{\"Self\":{\"DNSName\":\"uomocosa-desktop.tail4e4f92.ts.net.\",\"HostName\":\"x\"},\"Peer\":{}}";
        assert_eq!(
            Tailscale::dns_name_from_status_json(json).as_deref(),
            Some("uomocosa-desktop.tail4e4f92.ts.net")
        );
    }
}
