pub fn art_colours(name: &str) -> (u32, u32) {
    let palette: [(u32, u32); 5] = [
        (0x00f9_d27a, 0x00b5_391c),
        (0x009f_d0ff, 0x001b_3d6e),
        (0x00c9_e7b8, 0x002c_5a27),
        (0x00e8_d9f5, 0x005a_2d82),
        (0x00f5_e3b8, 0x008a_6d1c),
    ];
    let mut hash = 0_u32;
    for byte in name.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    palette.into_iter().nth(usize::try_from(hash % 5).unwrap_or(0)).unwrap_or((0, 0))
}

// no test_usage necessary
