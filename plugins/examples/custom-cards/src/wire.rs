//! The wire shim the host calls: postcard bytes both ways, the same exports as
//! the wasm-mill guest (`verdigris_alloc`, `verdigris_run`). The host passes one
//! `u32` switch: 0 hand over `crate::cards(..)`, 1 loop forever, 2 panic,
//! 3 hand over only the first request (for measuring what one more costs).

#[no_mangle]
pub extern "C" fn verdigris_alloc(len: u32) -> u32 {
    let layout = std::alloc::Layout::from_size_align((len as usize).max(1), 8)
        .unwrap_or(std::alloc::Layout::new::<u8>());
    let ptr = unsafe { std::alloc::alloc(layout) };
    ptr as u32
}

#[no_mangle]
pub extern "C" fn verdigris_run(ptr: u32, len: u32) -> u64 {
    let input = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let switch: u32 = postcard::from_bytes(input).unwrap_or(0);
    match switch {
        1 => loop {
            std::hint::spin_loop();
        },
        2 => panic!("guest panic (trial switch 2)"),
        _ => {}
    }
    let mut cards = magic_vocabulary::logic::Cards::default();
    crate::cards(&mut cards);
    if switch == 3 {
        cards.requests.truncate(1);
    }
    let out = postcard::to_allocvec(&cards).unwrap_or_default();
    let out_len = out.len() as u64;
    let boxed = out.into_boxed_slice();
    let out_ptr = Box::leak(boxed).as_ptr() as u64;
    out_ptr | (out_len << 32)
}
