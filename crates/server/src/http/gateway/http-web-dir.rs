use std::path::Path;

use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

/* the built web app, with index.html for unknown paths */
pub fn serve_web_dir(router: Router, web_dir: Option<&Path>) -> Router {
    match web_dir {
        Some(dir) => {
            let index = ServeFile::new(dir.join("index.html"));

            router.fallback_service(ServeDir::new(dir).fallback(index))
        }
        None => router,
    }
}
