use super::test_raw::*;
use super::test_rig::*;
use crate::preview::cookie::slot_cookie_name;

async fn signed_in_rig(
    upstream: &Upstream,
) -> (Rig, markhor_contract::preview::PreviewSlot, String) {
    let rig = Rig::new();
    let slot = rig.open(upstream).await;
    let cookie = rig.sign_in(&slot, Some("phone"), "/app?x=1").await;

    (rig, slot, cookie)
}

#[tokio::test]
async fn a_request_without_the_slot_cookie_gets_401_and_nothing_reaches_the_dev_server() {
    let up = Upstream::start(|_| ok("", "secret")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let bare = raw(slot.gateway_port, &get("/", None)).await;
    let name = slot_cookie_name(slot.gateway_port);
    let forged = raw(slot.gateway_port, &get("/", Some(&format!("{name}=guess")))).await;

    assert_eq!(bare.status, 401);
    assert_eq!(forged.status, 401);
    assert!(!bare.body.contains("secret"));
    assert!(up.heads().is_empty());
}

#[tokio::test]
async fn the_old_zenro_enter_path_still_takes_a_ticket() {
    let up = Upstream::start(|_| ok("", "page")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let grant = crate::preview::access::Grant {
        owner: None,
        path: "/".to_owned(),
        ui_origin: None,
    };
    let issued = rig
        .previews
        .ticket(rig.chat, slot.slot, grant)
        .await
        .unwrap();
    let entered = raw(
        slot.gateway_port,
        &get(&format!("/__zenro/enter?ticket={}", issued.ticket), None),
    )
    .await;

    assert_eq!(entered.status, 302);
    assert!(entered.header("set-cookie").is_some());
}

#[tokio::test]
async fn a_ticket_sets_an_http_only_strict_cookie_and_lands_on_the_path_without_the_ticket() {
    let up = Upstream::start(|_| ok("", "page")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let grant = crate::preview::access::Grant {
        owner: None,
        path: "/app?x=1".to_owned(),
        ui_origin: None,
    };
    let issued = rig
        .previews
        .ticket(rig.chat, slot.slot, grant)
        .await
        .unwrap();
    let entered = raw(
        slot.gateway_port,
        &get(&format!("/__markhor/enter?ticket={}", issued.ticket), None),
    )
    .await;
    let cookie = entered.header("set-cookie").unwrap();

    assert_eq!(entered.status, 302);
    assert_eq!(entered.header("location").as_deref(), Some("/app?x=1"));
    assert!(cookie.starts_with(&format!("__zenro_pv_{}=", slot.gateway_port)));
    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"));
    assert!(!cookie.contains(&issued.ticket));
    assert!(up.heads().is_empty());
}

#[tokio::test]
async fn a_ticket_works_once_and_a_second_use_signs_nobody_in() {
    let up = Upstream::start(|_| ok("", "page")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let grant = || crate::preview::access::Grant {
        owner: None,
        path: "/".to_owned(),
        ui_origin: None,
    };
    let issued = rig
        .previews
        .ticket(rig.chat, slot.slot, grant())
        .await
        .unwrap();
    let path = format!("/__markhor/enter?ticket={}", issued.ticket);
    let first = raw(slot.gateway_port, &get(&path, None)).await;
    let second = raw(slot.gateway_port, &get(&path, None)).await;

    assert_eq!(first.status, 302);
    assert_eq!(second.status, 401);
    assert!(second.header("set-cookie").is_none());
}

#[tokio::test]
async fn a_signed_in_request_reaches_only_its_upstream_as_localhost_without_markhor_cookies() {
    let up = Upstream::start(|_| ok("", "hello")).await;
    let (_rig, slot, cookie) = signed_in_rig(&up).await;
    let sent = format!("{cookie}; theme=dark");
    let reply = raw(slot.gateway_port, &get("/page?q=1", Some(&sent))).await;
    let head = up.heads().remove(0).to_lowercase();

    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, "hello");
    assert!(head.starts_with("get /page?q=1 http/1.1"));
    assert!(head.contains(&format!("host: localhost:{}", up.addr.port())));
    assert!(head.contains("x-forwarded-host: 100.64.0.9:9"));
    assert!(head.contains("x-forwarded-proto: http"));
    assert!(head.contains("cookie: theme=dark"));
    assert!(!head.contains("__markhor") && !head.contains("__zenro"));
}

#[tokio::test]
async fn another_previews_cookie_does_not_sign_in_here() {
    let first = Upstream::start(|_| ok("", "one")).await;
    let second = Upstream::start(|_| ok("", "two")).await;
    let rig = Rig::new();
    let slot_one = rig.open(&first).await;
    let slot_two = rig.open(&second).await;
    let cookie_one = rig.sign_in(&slot_one, None, "/").await;
    let value = cookie_one.split_once('=').unwrap().1;
    let renamed = format!("{}={value}", slot_cookie_name(slot_two.gateway_port));
    let carried = raw(slot_two.gateway_port, &get("/", Some(&cookie_one))).await;
    let forged = raw(slot_two.gateway_port, &get("/", Some(&renamed))).await;

    assert_eq!(carried.status, 401);
    assert_eq!(forged.status, 401);
    assert!(second.heads().is_empty());
}

#[tokio::test]
async fn a_request_naming_another_host_still_goes_only_to_the_slots_upstream() {
    let up = Upstream::start(|_| ok("", "ok")).await;
    let (_rig, slot, cookie) = signed_in_rig(&up).await;
    let request = format!(
        "GET http://169.254.169.254/latest/meta-data HTTP/1.1\r\nhost: 169.254.169.254\r\n\
         cookie: {cookie}\r\nconnection: close\r\n\r\n"
    );
    let reply = raw(slot.gateway_port, &request).await;
    let first_line = up.heads().remove(0).lines().next().unwrap().to_owned();

    assert_eq!(reply.status, 200);
    assert_eq!(first_line, "GET /latest/meta-data HTTP/1.1");
}

#[tokio::test]
async fn upstream_cookies_named_for_markhor_are_dropped_and_others_pass() {
    let up = Upstream::start(|_| {
        ok(
            "set-cookie: __zenro_pv_1=forged; Path=/\r\nset-cookie: app=1; Path=/\r\n",
            "x",
        )
    })
    .await;
    let (_rig, slot, cookie) = signed_in_rig(&up).await;
    let reply = raw(slot.gateway_port, &get("/", Some(&cookie))).await;

    assert_eq!(reply.headers("set-cookie"), ["app=1; Path=/"]);
}

#[tokio::test]
async fn an_absolute_redirect_to_the_dev_server_moves_to_the_slots_origin() {
    let up = Upstream::start(|_| {
        let text = "HTTP/1.1 302 Found\r\nlocation: http://localhost:{PORT}/login?x=1\r\n\
                    content-length: 0\r\nconnection: close\r\n\r\n";

        Reply::Bytes(text.as_bytes().to_vec())
    })
    .await;
    let (_rig, slot, cookie) = signed_in_rig(&up).await;
    let reply = raw(slot.gateway_port, &get("/", Some(&cookie))).await;

    assert_eq!(reply.status, 302);
    assert_eq!(
        reply.header("location").as_deref(),
        Some("http://100.64.0.9:9/login?x=1")
    );
}
