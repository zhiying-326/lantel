use axum::{
    http::{header::CACHE_CONTROL, header::CONTENT_TYPE, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use lantel_panel::PanelAssets;

pub async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    if let Ok(directory) = std::env::var("LANTEL_PANEL_DIR") {
        let root = std::path::Path::new(&directory);
        let file = root.join(path);
        if let Ok(bytes) = tokio::fs::read(&file).await {
            return serve(path, bytes);
        }
        if !path.contains('.') {
            if let Ok(bytes) = tokio::fs::read(root.join("index.html")).await {
                return serve("index.html", bytes);
            }
        }
    }

    if let Some(asset) = PanelAssets::get(path) {
        return serve(path, asset.data.into_owned());
    }
    if let Some(asset) = PanelAssets::get("index.html") {
        return serve("index.html", asset.data.into_owned());
    }
    (StatusCode::NOT_FOUND, "not found").into_response()
}

fn serve(path: &str, bytes: Vec<u8>) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    (
        [(CONTENT_TYPE, mime.as_ref())],
        [(CACHE_CONTROL, "no-cache")],
        bytes,
    )
        .into_response()
}
