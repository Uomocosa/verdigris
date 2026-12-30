use crate::{Change, TextLine};

pub fn printed(words: &str) -> TextLine {
    TextLine {
        words: words.to_owned(),
        change: Change::Printed,
    }
}

// no test_usage necessary
