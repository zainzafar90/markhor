use axum::body::Body;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;

/* fixed text; never echo the request */
fn page(status: StatusCode, message: &'static str) -> Response<Body> {
    let html = format!(
        "<!doctype html><meta charset=utf-8><title>Markhor preview</title><p>{message}</p>"
    );
    let mut response = Response::new(Body::from(html));

    *response.status_mut() = status;
    harden(&mut response);
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'"),
    );

    response
}

fn harden(response: &mut Response<Body>) {
    let headers = response.headers_mut();

    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
}

pub fn signed_out() -> Response<Body> {
    page(
        StatusCode::UNAUTHORIZED,
        "This preview needs a fresh sign-in. Reload it from Markhor.",
    )
}

pub fn stopped() -> Response<Body> {
    page(
        StatusCode::BAD_GATEWAY,
        "The dev server stopped. Press Retry in Markhor.",
    )
}

pub fn slow() -> Response<Body> {
    page(
        StatusCode::GATEWAY_TIMEOUT,
        "The dev server did not answer in time.",
    )
}

pub fn too_large() -> Response<Body> {
    page(
        StatusCode::PAYLOAD_TOO_LARGE,
        "That upload is over the 32 MiB preview limit.",
    )
}

pub fn unavailable() -> Response<Body> {
    page(
        StatusCode::SERVICE_UNAVAILABLE,
        "The preview could not complete that request. Try again.",
    )
}

pub fn bad_request() -> Response<Body> {
    page(StatusCode::BAD_REQUEST, "That request cannot be previewed.")
}

pub fn forbidden() -> Response<Body> {
    page(
        StatusCode::FORBIDDEN,
        "Another page may not open a connection to this preview.",
    )
}

pub fn not_found() -> Response<Body> {
    page(StatusCode::NOT_FOUND, "Nothing here.")
}

pub fn signed_in(location: &str, cookie: &str) -> Result<Response<Body>, String> {
    let mut response = Response::new(Body::empty());
    let place =
        HeaderValue::from_str(location).map_err(|error| format!("bad landing path: {error}"))?;
    let cookie = HeaderValue::from_str(cookie).map_err(|error| format!("bad cookie: {error}"))?;

    *response.status_mut() = StatusCode::FOUND;
    harden(&mut response);
    response.headers_mut().insert(header::LOCATION, place);
    response.headers_mut().insert(header::SET_COOKIE, cookie);

    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_is_uncacheable_and_carries_no_script() {
        for response in [
            signed_out(),
            stopped(),
            slow(),
            too_large(),
            unavailable(),
            bad_request(),
            forbidden(),
            not_found(),
        ] {
            let headers = response.headers();

            assert_eq!(headers[header::CACHE_CONTROL], "no-store");
            assert_eq!(
                headers[header::CONTENT_SECURITY_POLICY],
                "default-src 'none'"
            );
        }
    }

    #[test]
    fn the_sign_in_redirect_sets_the_cookie_and_hides_the_referrer() {
        let response = signed_in("/app", "c=1; HttpOnly").unwrap();

        assert_eq!(response.status(), StatusCode::FOUND);
        assert_eq!(response.headers()[header::LOCATION], "/app");
        assert_eq!(response.headers()[header::SET_COOKIE], "c=1; HttpOnly");
        assert_eq!(response.headers()[header::REFERRER_POLICY], "no-referrer");
    }

    #[test]
    fn a_landing_path_with_a_newline_is_refused_not_sent() {
        assert!(signed_in("/a\r\nSet-Cookie: x=1", "c=1").is_err());
    }
}
