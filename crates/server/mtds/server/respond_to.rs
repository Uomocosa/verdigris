use crate::{PageResponse, WebResponse};

#[cfg(not(target_family = "wasm"))]
pub fn respond_to(page: PageResponse) -> WebResponse {
    use axum::body::Body;
    use axum::http::StatusCode;
    use axum::response::{IntoResponse, Response};

    let status = StatusCode::from_u16(page.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut builder = Response::builder()
        .status(status)
        .header("Content-Type", page.content_type)
        .header("Cache-Control", "max-age=0, must-revalidate");
    if !page.etag.is_empty() {
        builder = builder.header("ETag", page.etag);
    }
    if page.is_gzip_encoded {
        builder = builder.header("Content-Encoding", "gzip");
    }
    builder
        .body(Body::from(page.body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

#[cfg(target_family = "wasm")]
pub fn respond_to(_page: PageResponse) -> WebResponse {
    0
}

#[cfg(test)]
mod tests {
    use super::respond_to;
    use crate::PageResponse;

    #[test]
    fn test_usage() {
        let response = respond_to(PageResponse {
            status: 200,
            content_type: "text/html".to_owned(),
            etag: String::new(),
            body: b"hi".to_vec(),
            is_gzip_encoded: false,
        });
        assert_eq!(response.status(), axum::http::StatusCode::OK);
    }
}
