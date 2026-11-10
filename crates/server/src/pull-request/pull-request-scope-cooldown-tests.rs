use std::path::Path;

use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};

use crate::pull_request::list_read::read_list;
use crate::pull_request::read::Reader;
use crate::pull_request::repo::Scope;
use crate::pull_request::state::PrCaches;

fn limited() -> PrFailure {
    PrFailure {
        class: PrFailureClass::GhRateLimited,
        reset_at: None,
    }
}

#[tokio::test]
async fn a_header_limit_blocks_other_prs_every_section_and_the_list() {
    let caches = PrCaches::default();
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing");
    let scope = Scope {
        dir: &missing,
        repo: "zain/site",
    };
    let reader = Reader {
        scope,
        caches: &caches,
    };

    assert_eq!(
        caches
            .header
            .get(
                scope.key(12),
                false,
                |_| std::time::Duration::ZERO,
                || { caches.load(scope, false, || async { Err(limited()) }) }
            )
            .await
            .unwrap_err(),
        limited()
    );
    assert_eq!(reader.header(13, false).await.unwrap_err(), limited());
    assert_eq!(reader.checks(13, false).await.err(), Some(limited()));
    assert_eq!(reader.conversation(13, false).await.unwrap_err(), limited());
    assert_eq!(reader.diff(13, false).await.unwrap_err(), limited());
    assert_eq!(
        read_list(scope, &caches, &Default::default(), 0, false)
            .await
            .err(),
        Some(limited())
    );
}

#[tokio::test]
async fn recovering_one_section_clears_the_scope_for_other_cache_keys() {
    let caches = PrCaches::default();
    let scope = Scope {
        dir: Path::new("/missing"),
        repo: "zain/site",
    };

    caches
        .load(scope, false, || async { Err::<u32, _>(limited()) })
        .await
        .unwrap_err();

    assert_eq!(
        caches.load(scope, true, || async { Ok(42) }).await.unwrap(),
        42
    );

    let identity = caches
        .identity
        .get(
            "another-key".into(),
            false,
            |_| std::time::Duration::ZERO,
            || caches.load(scope, false, || async { Ok("zain".to_owned()) }),
        )
        .await
        .unwrap();

    assert_eq!(identity.as_str(), "zain");
}
