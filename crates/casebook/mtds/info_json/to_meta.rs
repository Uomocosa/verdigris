use crate::fetch;
use crate::videos;

pub fn to_meta(info: &fetch::InfoJson, name: &videos::VideoName, url: &str) -> fetch::VideoMeta {
    fetch::VideoMeta {
        name: name.to_string(),
        url: url.to_owned(),
        id: info.id.clone(),
        title: info.title.clone(),
        channel: info.channel.clone(),
        uploader_id: info.uploader_id.clone(),
        upload_date: info.upload_date.clone(),
        description: info.description.clone(),
        fetched_at_epoch: info.epoch,
    }
}

#[cfg(test)]
mod tests {
    use super::to_meta;
    use crate::fetch;
    use crate::videos;

    #[test]
    fn test_usage() {
        let text = r#"{"id":"abc123","title":"A $40 reason","channel":"Attack on Cardboard","uploader_id":"@attackoncardboard","upload_date":"20261117","description":"Thanks for watching!","epoch":1796453728}"#;
        let info = fetch::InfoJson::try_from(text).unwrap();
        let name = videos::VideoName::try_from(String::from("probe_buysingles")).unwrap();
        let meta = to_meta(&info, &name, "https://www.youtube.com/shorts/abc123");
        assert_eq!(meta.name, "probe_buysingles");
        assert_eq!(meta.url, "https://www.youtube.com/shorts/abc123");
        assert_eq!(meta.id, "abc123");
        assert_eq!(meta.title, "A $40 reason");
        assert_eq!(meta.channel.as_deref(), Some("Attack on Cardboard"));
        assert_eq!(meta.uploader_id.as_deref(), Some("@attackoncardboard"));
        assert_eq!(meta.upload_date.as_deref(), Some("20261117"));
        assert_eq!(meta.description.as_deref(), Some("Thanks for watching!"));
        assert_eq!(meta.fetched_at_epoch, 1_796_453_728);
    }
}
