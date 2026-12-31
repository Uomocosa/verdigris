use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{DevicePixels, RenderImage, Size, SvgRenderer, SvgSize};
use mirrorworks::EmbeddedFiles;

use crate::cards;

pub fn image(
    icon: &cards::ManaSymbolIcon,
    renderer: &SvgRenderer,
    scale_factor: f32,
) -> Option<Arc<RenderImage>> {
    type SymbolFrames = HashMap<(PathBuf, u32), Arc<RenderImage>>;
    thread_local! {
        static SYMBOL_CACHE: RefCell<(SymbolFrames, VecDeque<(PathBuf, u32)>)> =
            RefCell::new((HashMap::new(), VecDeque::new()));
    }
    let path = cards::ManaSymbolIcon::svg_path(icon.symbol)?;
    let device_diameter = cards::TiltedImage::whole_number(icon.diameter * scale_factor).max(1);
    let key = (path.clone(), device_diameter);
    let cached = SYMBOL_CACHE.with(|cache| {
        let (frames, order) = &mut *cache.borrow_mut();
        let hit = frames.get(&key).cloned();
        if hit.is_some() {
            order.retain(|candidate| candidate != &key);
            order.push_back(key.clone());
        }
        hit
    });
    if let Some(image) = cached {
        return Some(image);
    }
    let bytes = EmbeddedFiles::read(&path)?;
    let parsed = renderer.parse_svg(&bytes).ok()?;
    let device = i32::try_from(device_diameter).unwrap_or(i32::MAX);
    let frame = renderer
        .render_parsed(
            &parsed,
            SvgSize::Size(Size::new(DevicePixels(device), DevicePixels(device))),
        )
        .ok()?;
    SYMBOL_CACHE.with(|cache| {
        let (frames, order) = &mut *cache.borrow_mut();
        let _ = frames.insert(key.clone(), Arc::clone(&frame));
        order.push_back(key);
        while frames.len() > 64 {
            let Some(oldest) = order.pop_front() else {
                break;
            };
            let _ = frames.remove(&oldest);
        }
    });
    Some(frame)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::cards;
    use gpui::SvgRenderer;
    use verdigris_rule_engine::cards::ManaSymbol;

    use super::image;

    #[test]
    fn test_usage() {
        let renderer = SvgRenderer::new(Arc::new(()));
        let icon = cards::ManaSymbolIcon {
            symbol: ManaSymbol::Green,
            diameter: 15.0,
        };
        let frame = image(&icon, &renderer, 2.0).expect("green symbol at thirty device pixels");
        let size = frame.size(0);
        assert_eq!(size.width.0, 30);
        assert_eq!(size.height.0, 30);
        let again = image(&icon, &renderer, 2.0).expect("cached symbol");
        assert_eq!(frame.id, again.id);
    }
}
