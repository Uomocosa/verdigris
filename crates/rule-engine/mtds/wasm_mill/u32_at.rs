pub fn u32_at(bytes: &[u8], at: &mut usize) -> Result<u32, String> {
    let end = at.checked_add(4).ok_or_else(|| String::from("the guest output is truncated"))?;
    let slice = bytes.get(*at..end).ok_or_else(|| String::from("the guest output is truncated"))?;
    *at = end;
    let raw: [u8; 4] =
        slice.try_into().map_err(|_| String::from("the guest output is truncated"))?;
    Ok(u32::from_le_bytes(raw))
}

#[cfg(test)]
mod tests {
    use super::u32_at;

    #[test]
    fn test_usage() {
        let mut at = 0_usize;
        assert_eq!(u32_at(&[1, 0, 0, 0, 2], &mut at), Ok(1));
        assert_eq!(at, 4);
        assert!(u32_at(&[1], &mut at).is_err());
    }
}
