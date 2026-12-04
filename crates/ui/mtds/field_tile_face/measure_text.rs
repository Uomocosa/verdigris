pub fn measure_text(
    text: &str,
    size: f32,
    weight: u16,
    options: &usvg::Options,
) -> Option<(f32, f32)> {
    let escaped =
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"110\" height=\"100\" viewBox=\"0 0 110 100\">\
         <text x=\"0\" y=\"0\" font-family=\"Inter\" font-size=\"{size}\" font-weight=\"{weight}\" \
         dominant-baseline=\"central\">{escaped}</text></svg>"
    );
    let tree = usvg::Tree::from_str(&svg, options).ok()?;
    let mut pending = vec![tree.root()];
    while let Some(group) = pending.pop() {
        for node in group.children() {
            match node {
                usvg::Node::Text(text_node) => {
                    let bounds = text_node.abs_bounding_box();
                    return Some((bounds.width(), bounds.height()));
                }
                usvg::Node::Group(child) => pending.push(child),
                usvg::Node::Path(_) | usvg::Node::Image(_) => {}
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::cards;

    use super::measure_text;

    #[test]
    fn test_usage() {
        let face = cards::FieldTileFace {
            name: "x".to_owned(),
            tint: 0,
            power_toughness: None,
            power_toughness_color: 0,
            counter_labels: Vec::new(),
            art_path: std::path::PathBuf::new(),
        };
        let options = face.svg_options(Arc::new(Vec::new()));
        let (width, height) = measure_text("+1/+1 ×2", 10.45, 700, &options).expect("Inter text");
        assert!(width > 10.0 && height > 4.0);
    }
}
