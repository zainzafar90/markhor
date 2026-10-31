use axum::http::Method;
use markhor_contract::transfer_steps::{FILE_CHUNK_BYTES, TRANSFER_JSON_BYTES};

/* axum's default for a JSON body; the step routes without their own cap */
const DEFAULT_BODY_BYTES: usize = 2 * 1024 * 1024;

/* None: the route reads no body, so none is collected; mirrors transfer-target-routes.rs */
pub fn step_body_limit(method: &Method, path: &str) -> Option<usize> {
    if method == Method::GET || method == Method::HEAD {
        return None;
    }

    let segments: Vec<&str> = path.split('/').collect();

    match segments.as_slice() {
        [.., "target-file", _] => Some(FILE_CHUNK_BYTES as usize),
        [.., "target", "begin" | "blocks"] => Some(TRANSFER_JSON_BYTES),
        _ => Some(DEFAULT_BODY_BYTES),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "01920000-0000-7000-8000-000000000001";

    #[test]
    fn reads_take_no_body_and_each_write_route_has_its_own_limit() {
        let path = |rest: &str| format!("/transfers/{ID}/{rest}");

        assert_eq!(step_body_limit(&Method::GET, &path("target/status")), None);

        assert_eq!(
            step_body_limit(&Method::GET, &path("source-file/patch")),
            None
        );

        assert_eq!(
            step_body_limit(&Method::PUT, &path("target-file/patch")),
            Some(FILE_CHUNK_BYTES as usize)
        );

        assert_eq!(
            step_body_limit(&Method::POST, &path("target/begin")),
            Some(TRANSFER_JSON_BYTES)
        );

        assert_eq!(
            step_body_limit(&Method::POST, &path("target/blocks")),
            Some(TRANSFER_JSON_BYTES)
        );

        assert_eq!(
            step_body_limit(&Method::POST, &path(&format!("source/{ID}/lock"))),
            Some(DEFAULT_BODY_BYTES)
        );

        assert_eq!(
            step_body_limit(&Method::POST, "/transfers/target-plan"),
            Some(DEFAULT_BODY_BYTES)
        );
    }
}
