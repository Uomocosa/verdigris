use crate::CardFace;

pub fn paste_rows(
    pixmap: &mut tiny_skia::Pixmap,
    source: &tiny_skia::Pixmap,
    paste_x: i64,
    paste_y: i64,
    clip_left: i64,
    clip_top: i64,
    clip_right: i64,
    clip_bottom: i64,
    corners: Option<(f32, f32, f32, f32, f32, f32)>,
) -> bool {
    let (width, height) = (i64::from(pixmap.width()), i64::from(pixmap.height()));
    let (source_w, _) = (i64::from(source.width()), i64::from(source.height()));
    let (source_pixels, _) = source.data().as_chunks::<4>();
    let (pixels, _) = pixmap.data_mut().as_chunks_mut::<4>();
    for (source_y, row) in
        source_pixels.chunks(usize::try_from(source_w).unwrap_or(usize::MAX)).enumerate()
    {
        let dy = paste_y.saturating_add(i64::try_from(source_y).unwrap_or(i64::MAX));
        if !(clip_top..clip_bottom).contains(&dy) || !(0..height).contains(&dy) {
            continue;
        }
        for (source_x, pixel) in row.iter().enumerate() {
            let dx = paste_x.saturating_add(i64::try_from(source_x).unwrap_or(i64::MAX));
            if !(clip_left..clip_right).contains(&dx) || !(0..width).contains(&dx) {
                continue;
            }
            if let Some((left, top, right, bottom, rx, ry)) = corners
                && !CardFace::inside_rounded(dx, dy, left, top, right, bottom, rx, ry)
            {
                continue;
            }
            let at = usize::try_from(dy.saturating_mul(width).saturating_add(dx))
                .ok()
                .filter(|index| *index < pixels.len());
            if let Some(slot) = at.and_then(|index| pixels.get_mut(index)) {
                *slot = *pixel;
            }
        }
    }
    true
}

// no test_usage necessary
