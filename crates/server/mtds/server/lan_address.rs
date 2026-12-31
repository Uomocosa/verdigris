pub fn lan_address() -> String {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0");
    let local = socket.and_then(|socket| {
        socket.connect("8.8.8.8:80")?;
        socket.local_addr()
    });
    match local {
        Ok(address) if !address.ip().is_unspecified() => address.ip().to_string(),
        _ => "127.0.0.1".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::lan_address;

    #[test]
    fn test_usage() {
        assert_ne!(lan_address(), "");
    }
}
