use std::time::Duration;

use markhor_contract::antigravity::{AntigravityProblem, AntigravityStatus};
use serde_json::json;

use crate::acp::config::load_agents;
use crate::antigravity::config::Config;
use crate::antigravity::pin::{Pin, Unsupported};
use crate::antigravity::service::Antigravity;
use crate::antigravity::service_rig::{config, rig, rig_with, settled};
use crate::antigravity::test_kit::Reply;

#[tokio::test]
async fn an_unsupported_platform_is_named_and_nothing_is_created() {
    let dir = tempfile::tempdir().unwrap();
    let none = Err(Unsupported {
        os: "windows",
        arch: "x86_64",
    });
    let service = Antigravity::new(config(dir.path(), none, Vec::new()));

    assert_eq!(service.view().await.status, AntigravityStatus::Unsupported);
    assert!(service.install().await.is_err());
    assert!(!dir.path().join("agents").exists());
}

#[tokio::test]
async fn listing_an_uninstalled_agent_downloads_and_creates_nothing() {
    let rig = rig(json!({})).await;

    assert_eq!(
        rig.service.view().await.status,
        AntigravityStatus::NotInstalled
    );
    assert!(!rig.dir.path().join("agents").exists());
    assert!(rig.service.sign_in().await.is_err());
}

#[tokio::test]
async fn install_then_sign_in_required_then_signed_in() {
    let rig = rig(json!({})).await;

    rig.service.install().await.unwrap();

    let view = settled(&rig.service).await;

    assert_eq!(view.status, AntigravityStatus::SignedOut);
    assert_eq!(view.version.as_deref(), Some("9.9.9"));
    assert_eq!(view.problem, None);
    assert_eq!(
        load_agents(rig.dir.path()).unwrap()[0].id.as_str(),
        "antigravity"
    );

    rig.service.sign_in().await.unwrap();

    let view = settled(&rig.service).await;

    assert_eq!(view.status, AntigravityStatus::Ready);
    assert_eq!(view.problem, None);
}

#[tokio::test]
async fn an_agent_that_is_already_signed_in_reads_ready_after_install() {
    let rig = rig(json!({})).await;

    std::fs::write(rig.dir.path().join("signed-in"), "").unwrap();
    rig.service.install().await.unwrap();

    assert_eq!(settled(&rig.service).await.status, AntigravityStatus::Ready);
}

#[tokio::test]
async fn a_sign_in_the_user_abandons_ends_signed_out_without_a_problem() {
    let rig = rig(json!({ "authenticate_sleep": 30 })).await;

    rig.service.install().await.unwrap();
    settled(&rig.service).await;
    rig.service.sign_in().await.unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;

    assert_eq!(
        rig.service.cancel().await.status,
        AntigravityStatus::SigningIn
    );

    let view = settled(&rig.service).await;

    assert_eq!(view.status, AntigravityStatus::SignedOut);
    assert_eq!(view.problem, None);
}

#[tokio::test]
async fn a_wrong_checksum_reports_the_class_and_installs_nothing() {
    let rig = rig(json!({})).await;
    let bad = Pin {
        sha256: "0".repeat(64),
        ..rig.pin.clone()
    };
    let service = Antigravity::new(config(rig.dir.path(), Ok(bad), rig.args.clone()));

    service.install().await.unwrap();

    let view = settled(&service).await;

    assert_eq!(view.status, AntigravityStatus::NotInstalled);
    assert_eq!(view.problem, Some(AntigravityProblem::ChecksumMismatch));
    assert!(load_agents(rig.dir.path()).unwrap().is_empty());
}

#[tokio::test]
async fn cancelling_a_stalled_install_leaves_nothing_installed_and_no_problem() {
    let rig = rig_with(Reply::Stalls, json!({})).await;

    rig.service.install().await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    rig.service.cancel().await;

    let view = settled(&rig.service).await;

    assert_eq!(view.status, AntigravityStatus::NotInstalled);
    assert_eq!(view.problem, None);
    assert!(
        rig.dir
            .path()
            .join("agents/antigravity")
            .read_dir()
            .unwrap()
            .next()
            .is_none()
    );
}

#[tokio::test]
async fn settings_set_to_oauth_business_refuse_sign_in_with_a_note() {
    let rig = rig(json!({})).await;

    rig.service.install().await.unwrap();
    settled(&rig.service).await;

    let home = rig.dir.path().join("gemini-home");

    std::fs::create_dir_all(home.join("antigravity-acp")).unwrap();
    std::fs::write(
        home.join("antigravity-acp").join("settings.json"),
        r#"{"auth":{"type":"oauth-business"}}"#,
    )
    .unwrap();

    let business = Config {
        home: Some(home.into_os_string()),
        ..config(rig.dir.path(), Ok(rig.pin.clone()), rig.args.clone())
    };
    let error = Antigravity::new(business).sign_in().await.unwrap_err();

    assert!(error.to_string().contains("oauth-business"));
}

#[tokio::test]
async fn a_relative_settings_folder_refuses_sign_in() {
    let rig = rig(json!({})).await;

    rig.service.install().await.unwrap();
    settled(&rig.service).await;

    let relative = Config {
        home: Some("relative/.gemini".into()),
        ..config(rig.dir.path(), Ok(rig.pin.clone()), rig.args.clone())
    };

    assert!(Antigravity::new(relative).sign_in().await.is_err());
}
