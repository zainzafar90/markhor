use std::path::Path;

use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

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

            router
                .nest_service("/assets", assets)
                .fallback_service(files)
        }
        None => router,
    }
}
