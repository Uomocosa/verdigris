#[cfg(test)]
pub fn missing_page_message() -> String {
    "the built page is missing (no index.html under the just server page folder): \
         build it with the just server recipe steps: \
         cargo build --release -p verdigris-ui --lib --target wasm32-unknown-unknown && \
         wasm-bindgen --target web --remove-name-section --out-dir $CARGO_TARGET_DIR/release/page \
         $CARGO_TARGET_DIR/wasm32-unknown-unknown/release/verdigris_ui.wasm && \
         cp crates/server/assets/index.html $CARGO_TARGET_DIR/release/page/"
        .to_owned()
}

// no test_usage necessary
