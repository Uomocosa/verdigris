pub fn content_type_for(name: &str) -> String {
    let extension = name.rsplit('.').next().unwrap_or("");
    let content_type = match extension {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };
    content_type.to_owned()
}

#[cfg(test)]
mod tests {
    use super::content_type_for;

    #[test]
    fn test_usage() {
        assert_eq!(content_type_for("verdigris_ui_bg.wasm"), "application/wasm");
        assert_eq!(content_type_for("index.html"), "text/html; charset=utf-8");
        assert_eq!(
            content_type_for("verdigris_ui.js"),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(content_type_for("no-extension"), "application/octet-stream");
    }
}
