use std::path::Path;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, X_FRAME_OPTIONS};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeader;

/* hashed names never change */
const ASSET_CACHE: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");
/* a cached shell pins an old build */
const SHELL_CACHE: HeaderValue = HeaderValue::from_static("no-cache");
/* no site may frame the app shell */
const FRAME_DENY: HeaderValue = HeaderValue::from_static("DENY");
const FRAME_ANCESTORS: HeaderValue = HeaderValue::from_static("frame-ancestors 'none'");

/* built web app; unknown paths get index.html */
pub fn serve_web_dir(router: Router, web_dir: Option<&Path>) -> Router {
    match web_dir {
        Some(dir) => {
            let index = ServeFile::new(dir.join("index.html"))
                .precompressed_br()
                .precompressed_gzip();
            /* a missing chunk must 404, never the shell */
            let assets = ServeDir::new(dir.join("assets"))
                .precompressed_br()
                .precompressed_gzip();
            let files = ServeDir::new(dir)
                .precompressed_br()
                .precompressed_gzip()
                .fallback(index);

            let shell = SetResponseHeader::if_not_present(files, CACHE_CONTROL, SHELL_CACHE);
            let shell = SetResponseHeader::if_not_present(shell, X_FRAME_OPTIONS, FRAME_DENY);
            let shell =
                SetResponseHeader::if_not_present(shell, CONTENT_SECURITY_POLICY, FRAME_ANCESTORS);

            router
                .nest_service(
                    "/assets",
                    SetResponseHeader::if_not_present(assets, CACHE_CONTROL, ASSET_CACHE),
                )
                .fallback_service(shell)
        }
        None => router,
    }
}
