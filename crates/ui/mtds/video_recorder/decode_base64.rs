#[cfg(test)]
pub fn decode_base64(text: &str) -> Vec<u8> {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut values = [255_u8; 256];
    for (index, byte) in TABLE.iter().enumerate() {
        values[usize::from(*byte)] = u8::try_from(index).unwrap_or(255);
    }
    let mut out: Vec<u8> = Vec::new();
    let mut accumulator: u32 = 0;
    let mut bits = 0_u32;
    for byte in text.bytes() {
        if byte == b'=' {
            break;
        }
        let value = values[usize::from(byte)];
        if value == 255 {
            continue;
        }
        accumulator = (accumulator << 6) | u32::from(value);
        bits = bits.saturating_add(6);
        if bits >= 8 {
            bits = bits.saturating_sub(8);
            out.push(u8::try_from((accumulator >> bits) & 0xff).unwrap_or(0));
        }
    }
    out
}

// no test_usage necessary
