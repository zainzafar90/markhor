//! CORS preflight over the real loopback socket. An allowed origin's
//! preflight succeeds without a bearer token. Any other origin, method,
//! header or route is refused with no Access-Control-Allow-Origin, and no
//! preflight ever touches storage.

mod support;

use serde_json::Value;
use support::http::*;
use support::*;

/// OPTIONS preflight, deliberately sent without a bearer token.
fn preflight<'a>(path: String, origin: &'a str, method: &'a str, headers: &'a str) -> Req<'a> {
    let mut req = Req::get(path, "");
    req.method = "OPTIONS";
    req.token = None;
    req.origin = Some(origin);
    req.headers = vec![
        ("Access-Control-Request-Method", method),
        ("Access-Control-Request-Headers", headers),
    ];
    req
}

fn assert_no_cors_grant(reply: &Reply) {
    assert!(
        reply
            .header_values("access-control-allow-origin")
            .is_empty()
    );
    assert!(
        reply
            .header_values("access-control-allow-methods")
            .is_empty()
    );
}

#[tokio::test]
async fn allowed_origin_preflight_needs_no_token_and_is_exact() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let cases = [
        (commands_path(CONV), "POST"),
        (format!("/v1/conversations/{CONV}/queue"), "GET"),
        ("/v1/commands/c-1".to_owned(), "GET"),
    ];
    for (path, method) in cases {
        let req = preflight(path.clone(), ORIGIN, method, "authorization, content-type");
        let reply = send_full(server.addr, &req).await;
        assert_eq!(reply.status, 204, "{path}");
        assert_eq!(reply.header_values("access-control-allow-origin"), [ORIGIN]);
        assert_eq!(
            reply.header_values("access-control-allow-methods"),
            [method]
        );
        assert_eq!(
            reply.header_values("access-control-allow-headers"),
            ["authorization, content-type"]
        );
        assert_eq!(reply.header_values("access-control-max-age"), ["600"]);
        let vary = reply.header_values("vary").join(",");
        assert!(vary.contains("Origin") && vary.contains("Access-Control-Request-Method"));
        assert!(vary.contains("Access-Control-Request-Headers"));
        // Bearer-token auth, not cookies: credentials are never granted.
        assert!(
            reply
                .header_values("access-control-allow-credentials")
                .is_empty()
        );
    }
    // Header names are case-insensitive; an empty list is fine.
    let mixed = preflight(
        commands_path(CONV),
        ORIGIN,
        "POST",
        "Content-Type,AUTHORIZATION",
    );
    assert_eq!(send_full(server.addr, &mixed).await.status, 204);
    let none = preflight(commands_path(CONV), ORIGIN, "POST", "");
    assert_eq!(send_full(server.addr, &none).await.status, 204);
    assert_eq!(counts(&store), (0, 0, 0));
    server.stop().await;
}

#[tokio::test]
async fn disallowed_origin_method_header_or_route_is_refused() {
    let (_dir, store) = temp_store();
    let server = TestServer::start(store.clone()).await;
    let cmds = commands_path(CONV);
    let cases = [
        // Origins must match exactly: scheme, host and port.
        preflight(
            cmds.clone(),
            "https://evil.example",
            "POST",
            "authorization",
        ),
        preflight(
            cmds.clone(),
            "http://localhost:5173",
            "POST",
            "authorization",
        ),
        preflight(
            cmds.clone(),
            "http://127.0.0.1:5174",
            "POST",
            "authorization",
        ),
        preflight(cmds.clone(), "null", "POST", "authorization"),
        // Methods are limited to each route's real method.
        preflight(cmds.clone(), ORIGIN, "GET", "authorization"),
        preflight(cmds.clone(), ORIGIN, "DELETE", "authorization"),
        preflight("/v1/commands/c-1".into(), ORIGIN, "POST", "authorization"),
        preflight("/v1/commands/c-1".into(), ORIGIN, "PUT", "content-type"),
        // Only Authorization and Content-Type may be sent.
        preflight(cmds.clone(), ORIGIN, "POST", "authorization, x-device-id"),
        preflight(cmds.clone(), ORIGIN, "POST", "cookie"),
        // Only real API routes.
        preflight("/v1/admin".into(), ORIGIN, "GET", ""),
        preflight("/v1/commands/".into(), ORIGIN, "GET", ""),
        preflight(format!("{cmds}/extra"), ORIGIN, "POST", ""),
    ];
    for req in &cases {
        let reply = send_full(server.addr, req).await;
        assert_eq!(reply.status, 403, "{} {:?}", req.path, req.headers);
        assert_no_cors_grant(&reply);
        assert_eq!(reply.body["acknowledged"], Value::Bool(false));
    }
    assert_eq!(counts(&store), (0, 0, 0));
    server.stop().await;
}
