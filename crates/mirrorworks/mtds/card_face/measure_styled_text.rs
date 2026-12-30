use crate::CardFace;

pub fn measure_styled_text(
    text: &str,
    size: f32,
    weight: u16,
    family: &str,
    style: &str,
    letter_spacing: f32,
    options: &usvg::Options,
) -> Option<(f32, f32)> {
    let escaped = CardFace::escape_text(text);
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"2000\" height=\"200\" \
         viewBox=\"0 0 2000 200\"><text x=\"0\" y=\"100\" font-family=\"{family}\" \
         font-size=\"{size}\" font-weight=\"{weight}\" font-style=\"{style}\" \
         letter-spacing=\"{letter_spacing}\" \
         font-variation-settings=\"'wght' {weight}\" dominant-baseline=\"central\">\
         {escaped}</text></svg>"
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

// no test_usage necessary
