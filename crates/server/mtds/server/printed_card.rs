use crate::{CardImageManifest, PageResponse, Server};

pub fn printed_card(server: &Server, name: &str) -> PageResponse {
    let not_found = PageResponse {
        status: 404,
        content_type: "text/plain; charset=utf-8".to_owned(),
        etag: String::new(),
        body: Vec::new(),
        is_gzip_encoded: false,
    };
    if !Server::is_known_card(name) {
        return not_found;
    }
    let manifest = CardImageManifest::from(server.cards_dir.as_path());
    if let Some(printed) = manifest.printed_for(name)
        && let Ok(text) = serde_json::to_string(&printed)
    {
        return PageResponse {
            status: 200,
            content_type: "application/json".to_owned(),
            etag: String::new(),
            body: text.into_bytes(),
            is_gzip_encoded: false,
        };
    }
    if manifest.is_negative(name, Server::now_secs()) {
        return not_found;
    }
    server.card_images.queue(name);
    PageResponse {
        status: 202,
        content_type: "text/plain; charset=utf-8".to_owned(),
        etag: String::new(),
        body: Vec::new(),
        is_gzip_encoded: false,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use crate::{CardImageDownloader, CardImageManifest, FetchedCardImage, PrintedCard, Server};

    use super::printed_card;

    #[test]
    fn test_usage() {
        fn bears_printed() -> PrintedCard {
            PrintedCard {
                oracle_text: String::new(),
                flavor_text: None,
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut manifest = CardImageManifest::default();
        manifest.record_fetch(
            "Grizzly Bears",
            &FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: bears_printed().artist,
                printed: Some(bears_printed()),
                art_crop: Vec::new(),
            },
            0,
        );
        manifest.save(dir.path());
        let downloader = Arc::new(CardImageDownloader::from(dir.path().to_path_buf()));
        let server = Server::from_parts_with_card_images(
            "s".to_owned(),
            PathBuf::from("page"),
            dir.path().to_path_buf(),
            downloader,
        );
        let found = printed_card(&server, "Grizzly Bears");
        assert_eq!(found.status, 200);
        assert_eq!(found.content_type, "application/json");
        let parsed: PrintedCard = serde_json::from_slice(&found.body).expect("printed card JSON");
        assert_eq!(parsed, bears_printed());
        assert_eq!(printed_card(&server, "Not A Real Card").status, 404);
        assert_eq!(printed_card(&server, "Forest").status, 202);
    }
}
