use crate::cards;

pub fn picture_url(source: &cards::RemoteImageSource, name: &str) -> String {
    format!(
        "{}{}",
        source.as_str(),
        cards::RemoteImageSource::encoded_name(name)
    )
}

// no test_usage necessary
