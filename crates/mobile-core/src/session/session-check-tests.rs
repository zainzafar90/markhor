use crate::ffi::ffi_error::CoreError;
use crate::session::session_demo_kit::demo;

#[tokio::test]
async fn a_check_returns_titles_of_chats_that_need_you_or_failed() {
    let session = demo().await;
    let alerts = session.check_attention().await.unwrap();
    let failed: Vec<_> = alerts.iter().filter(|each| each.failed).collect();

    assert_eq!(alerts.len(), 4);
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].title, "Migrate the billing job");
    assert!(!alerts[0].failed);
}

#[tokio::test]
async fn a_check_while_unpaired_says_so() {
    use crate::ffi::ffi_listener::Notifier;

    struct Quiet;

    impl crate::ffi::ffi_traits::ClientListener for Quiet {
        fn on_change(&self, _scope: crate::ffi::ffi_records::ChangeScope) {}
    }

    let handle = tokio::runtime::Handle::current();
    let notifier = Notifier::new(std::sync::Arc::new(Quiet), handle.clone()).unwrap();
    let options = crate::session::session_core::Options {
        user_agent: "test".to_owned(),
        cache_dir: String::new(),
        allow_loopback_http: false,
    };
    let session = crate::session::session_core::Session::new(
        handle,
        notifier,
        std::sync::Arc::new(EmptyVault),
        options,
    )
    .unwrap();

    assert!(matches!(
        session.check_attention().await,
        Err(CoreError::Unpaired)
    ));
}

struct EmptyVault;

impl crate::ffi::ffi_traits::CredentialVault for EmptyVault {
    fn load(&self) -> Result<Option<String>, crate::ffi::ffi_traits::VaultError> {
        Ok(None)
    }

    fn save(&self, _record: String) -> Result<(), crate::ffi::ffi_traits::VaultError> {
        Ok(())
    }

    fn clear(&self) -> Result<(), crate::ffi::ffi_traits::VaultError> {
        Ok(())
    }
}
