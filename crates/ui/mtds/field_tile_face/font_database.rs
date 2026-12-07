use std::sync::{Arc, OnceLock};

const CINZEL: &[u8] = include_bytes!("../../assets/fonts/Cinzel.ttf");
const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");

pub fn font_database() -> &'static Arc<fontdb::Database> {
    static FONTS: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    FONTS.get_or_init(|| {
        let mut database = fontdb::Database::new();
        database.load_font_data(CINZEL.to_vec());
        database.load_font_data(INTER.to_vec());
        Arc::new(database)
    })
}

#[cfg(test)]
mod tests {
    use super::font_database;

    #[test]
    fn test_usage() {
        let database = font_database();
        assert!(
            database
                .faces()
                .any(|face| face.families.iter().any(|(family, _)| family.contains("Cinzel")))
        );
        assert!(
            database
                .faces()
                .any(|face| face.families.iter().any(|(family, _)| family.contains("Inter")))
        );
    }
}
