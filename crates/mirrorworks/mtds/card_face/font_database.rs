use std::sync::{Arc, OnceLock};

const ALEGREYA: &[u8] = include_bytes!("../../assets/fonts/Alegreya.ttf");
const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");
const STIX: &[u8] = include_bytes!("../../assets/fonts/STIXTwoText.ttf");
const STIX_ITALIC: &[u8] = include_bytes!("../../assets/fonts/STIXTwoText-Italic.ttf");

pub fn font_database() -> &'static Arc<fontdb::Database> {
    static FONTS: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    FONTS.get_or_init(|| {
        let mut database = fontdb::Database::new();
        database.load_font_data(ALEGREYA.to_vec());
        database.load_font_data(INTER.to_vec());
        database.load_font_data(STIX.to_vec());
        database.load_font_data(STIX_ITALIC.to_vec());
        Arc::new(database)
    })
}

// no test_usage necessary
