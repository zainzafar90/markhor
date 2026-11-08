use markhor_contract::ids::ConversationId;
use p256::ecdsa::SigningKey;
use rand_core::OsRng;

use super::*;

/* RFC 8291 section 5 example */
const RFC_PLAINTEXT: &[u8] = b"When I grow up, I want to be a watermelon";
const RFC_CIPHERTEXT: &str = "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN";
const RFC_UA_PRIVATE: &str = "q1dXpw3UpT5VOmu_cf_v6ih07Aems3njxI-JWgLcM94";
const RFC_UA_PUBLIC: &str =
    "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4";
const RFC_AUTH: &str = "BTBZMqHH6r4Tts7J_aSIgg";

fn ua_secret() -> p256::SecretKey {
    p256::SecretKey::from_slice(&decode(RFC_UA_PRIVATE).unwrap()).unwrap()
}

fn rfc_auth() -> Auth {
    Auth::from_exact_iter(decode(RFC_AUTH).unwrap()).unwrap()
}

fn notice() -> PushNotice {
    let conversation_id = ConversationId::new_v7();

    PushNotice {
        conversation_id: Some(conversation_id),
        title: "Fix flaky queue".to_owned(),
        body: "Needs approval: Bash".to_owned(),
        tag: format!("markhor:{conversation_id}"),
    }
}

#[test]
fn the_rfc_8291_example_message_decrypts_with_the_crate_we_encrypt_with() {
    let plaintext =
        web_push_native::decrypt(decode(RFC_CIPHERTEXT).unwrap(), &ua_secret(), &rfc_auth())
            .unwrap();

    assert_eq!(plaintext, RFC_PLAINTEXT);
}

#[test]
fn a_push_to_the_rfc_example_device_decrypts_to_the_notice_json() {
    let key = VapidKey::new(SigningKey::random(&mut OsRng));
    let target = PushTarget {
        endpoint: "https://web.push.apple.com/QGx".to_owned(),
        p256dh: RFC_UA_PUBLIC.to_owned(),
        auth: RFC_AUTH.to_owned(),
    };
    let notice = notice();
    let request = push_request(&key, &target, &notice, 1_000).unwrap();
    let headers = request.headers().clone();
    let body = web_push_native::decrypt(request.into_body(), &ua_secret(), &rfc_auth()).unwrap();
    let shown: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(shown["title"], "Fix flaky queue");
    assert_eq!(shown["body"], "Needs approval: Bash");
    assert_eq!(shown["tag"], notice.tag);
    assert_eq!(
        shown["conversation_id"],
        notice.conversation_id.unwrap().to_string()
    );
    assert_eq!(headers["content-encoding"], "aes128gcm");
    assert_eq!(headers["ttl"], PUSH_TTL.as_secs().to_string().as_str());
    assert_eq!(headers["topic"], notice.topic().as_str());
    assert_eq!(headers["urgency"], "high");
    assert!(
        headers["authorization"]
            .to_str()
            .unwrap()
            .starts_with("vapid t=")
    );
}

#[test]
fn a_notice_without_a_chat_sends_a_null_conversation() {
    let key = VapidKey::new(SigningKey::random(&mut OsRng));
    let target = PushTarget {
        endpoint: "https://web.push.apple.com/QGx".to_owned(),
        p256dh: RFC_UA_PUBLIC.to_owned(),
        auth: RFC_AUTH.to_owned(),
    };
    let notice = PushNotice {
        conversation_id: None,
        ..notice()
    };
    let request = push_request(&key, &target, &notice, 1_000).unwrap();
    let headers = request.headers().clone();
    let body = web_push_native::decrypt(request.into_body(), &ua_secret(), &rfc_auth()).unwrap();
    let shown: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(shown["conversation_id"].is_null());
    assert_eq!(headers["topic"], notice.topic().as_str());
}

#[test]
fn a_corrupt_stored_key_fails_loudly_instead_of_sending() {
    let key = VapidKey::new(SigningKey::random(&mut OsRng));
    let target = PushTarget {
        endpoint: "https://push.test/x".to_owned(),
        p256dh: RFC_UA_PUBLIC.to_owned(),
        auth: "AAAA".to_owned(),
    };

    assert!(push_request(&key, &target, &notice(), 1).is_err());
}
