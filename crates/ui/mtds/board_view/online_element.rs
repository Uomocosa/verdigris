use crate::layout;
use crate::online;

pub fn online_element(
    name: &str,
    action: &str,
    rect: layout::Rect,
    index: Option<u32>,
    code: Option<String>,
    data_name: Option<String>,
) -> online::PageElement {
    online::PageElement {
        name: name.to_owned(),
        place: "screen".to_owned(),
        card: None,
        owner: None,
        is_tapped: false,
        is_attacking: false,
        can_act: true,
        rect: Some([rect.x, rect.y, rect.width, rect.height]),
        action: Some(action.to_owned()),
        index,
        code,
        data_name,
    }
}

// no test_usage necessary
