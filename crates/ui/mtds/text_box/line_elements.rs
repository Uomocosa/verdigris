use gpui::{AnyElement, IntoElement, ParentElement, div};

use crate::cards;

pub fn line_elements(view: &cards::TextBox, line: &str) -> Vec<AnyElement> {
    let mut elements = Vec::new();
    let mut rest = line;
    while let Some((plain, after)) = rest.split_once('{') {
        if !plain.is_empty() {
            elements.push(div().child(plain.to_owned()).into_any_element());
        }
        if let Some((token, tail)) = after.split_once('}') {
            let symbol = cards::TextBox::symbol(token);
            elements.push(cards::TextBox::symbol_element(
                symbol,
                view.width * cards::RULES_ICON_RATIO,
            ));
            rest = tail;
        } else {
            elements.push(div().child(rest.to_owned()).into_any_element());
            return elements;
        }
    }
    if !rest.is_empty() {
        elements.push(div().child(rest.to_owned()).into_any_element());
    }
    elements
}

#[cfg(test)]
mod tests {
    use crate::cards;

    use super::line_elements;

    #[test]
    fn test_usage() {
        let view = cards::TextBox {
            width: cards::CARD_REFERENCE_WIDTH,
            lines: Vec::new(),
        };
        assert_eq!(line_elements(&view, "({T}: Add {G}.)").len(), 5);
        assert_eq!(line_elements(&view, "no symbols").len(), 1);
        assert_eq!(line_elements(&view, "{unclosed").len(), 1);
    }
}
