use markhor_adapter_fake::{FakeSession, FakeSessions};
use markhor_contract::session_import::{SessionReadiness, SessionRow};

use super::*;

fn session(folder: &Path, id: &str, modified_ms: u64) -> FakeSession {
    FakeSession {
        row: SessionRow {
            native_session_id: NativeSessionId(id.to_owned()),
            title: id.to_owned(),
            preview: None,
            modified_ms,
            size_bytes: 1,
            maybe_open: false,
            readiness: SessionReadiness::Ready,
            conversation_id: None,
            account: None,
        },
        folder: folder.to_owned(),
        tail: Ok(SessionTail {
            title: id.to_owned(),
            messages: Vec::new(),
            total: 0,
            path: folder.join(id),
        }),
    }
}

fn query(folder: &Path, limit: usize, after: Option<SessionCursor>) -> SessionQuery {
    SessionQuery {
        folders: vec![folder.to_path_buf()],
        limit,
        after,
        now_ms: 0,
    }
}

type Labelled = Vec<(String, Box<dyn SessionStore>)>;

fn two_folders() -> (FakeSessions, Labelled, PathBuf) {
    let project = PathBuf::from("/work/app");
    let default = FakeSessions::default();
    let account = FakeSessions::default();

    default.add(session(&project, "d-old", 1_000));
    default.add(session(&project, "d-new", 4_000));
    account.add(session(&project, "a-mid", 3_000));
    account.add(session(&project, "a-oldest", 500));

    (
        default,
        vec![("Work".to_owned(), Box::new(account))],
        project,
    )
}

fn ids(page: &SessionPage) -> Vec<&str> {
    page.sessions
        .iter()
        .map(|row| row.native_session_id.0.as_str())
        .collect()
}

#[test]
fn sessions_from_the_default_and_an_account_folder_list_together_newest_first() {
    let (default, accounts, project) = two_folders();
    let page = list_all(&default, &accounts, &query(&project, 10, None)).unwrap();

    assert_eq!(ids(&page), ["d-new", "a-mid", "d-old", "a-oldest"]);
    assert_eq!(page.next, None);
}

#[test]
fn each_row_names_the_account_folder_it_was_found_under() {
    let (default, accounts, project) = two_folders();
    let page = list_all(&default, &accounts, &query(&project, 10, None)).unwrap();
    let labels: Vec<_> = page
        .sessions
        .iter()
        .map(|row| row.account.as_deref())
        .collect();

    assert_eq!(
        labels,
        [Some("Default"), Some("Work"), Some("Default"), Some("Work")]
    );
}

#[test]
fn a_page_cut_across_both_folders_continues_from_its_last_row() {
    let (default, accounts, project) = two_folders();
    let first = list_all(&default, &accounts, &query(&project, 3, None)).unwrap();

    assert_eq!(ids(&first), ["d-new", "a-mid", "d-old"]);

    let second = list_all(&default, &accounts, &query(&project, 3, first.next)).unwrap();

    assert_eq!(ids(&second), ["a-oldest"]);
    assert_eq!(second.next, None);
}

fn keyed(labelled: Labelled) -> Vec<(AccountId, Box<dyn SessionStore>)> {
    labelled
        .into_iter()
        .map(|(_, store)| (AccountId(uuid::Uuid::from_u128(7)), store))
        .collect()
}

#[test]
fn a_session_only_an_account_folder_has_is_read_from_there_and_names_it() {
    let (default, labelled, project) = two_folders();
    let accounts = keyed(labelled);
    let id = NativeSessionId("a-mid".to_owned());
    let (_, found) = read_any(&default, &accounts, &id, std::slice::from_ref(&project)).unwrap();

    assert_eq!(found, Some(accounts[0].0));
    assert_eq!(
        read_any(
            &default,
            &accounts,
            &NativeSessionId("none".to_owned()),
            &[project]
        ),
        Err(SessionError::NotFound)
    );
}

#[test]
fn a_session_in_the_default_folder_stays_on_default_even_if_an_account_has_it() {
    let (default, labelled, project) = two_folders();
    let shared = FakeSessions::default();

    shared.add(session(&project, "d-old", 1_000));

    let mut accounts = keyed(labelled);

    accounts.insert(0, (AccountId(uuid::Uuid::from_u128(9)), Box::new(shared)));

    let id = NativeSessionId("d-old".to_owned());
    let (_, found) = read_any(&default, &accounts, &id, &[project]).unwrap();

    assert_eq!(found, None);
}

#[test]
fn only_claude_and_codex_have_account_session_stores() {
    let id = AccountId(uuid::Uuid::from_u128(1));
    let rows = || vec![(id, PathBuf::from("/accounts/one"))];

    assert_eq!(keyed_stores(Harness::Claude, rows()).len(), 1);
    assert_eq!(keyed_stores(Harness::Codex, rows()).len(), 1);
    assert!(keyed_stores(Harness::Pi, rows()).is_empty());
}

struct Unreadable;

impl SessionStore for Unreadable {
    fn list(&self, _: &SessionQuery) -> Result<SessionPage, SessionError> {
        Err(SessionError::Unreadable("PermissionDenied".to_owned()))
    }

    fn read(&self, _: &NativeSessionId, _: &[PathBuf]) -> Result<SessionTail, SessionError> {
        Err(SessionError::NotFound)
    }
}

#[test]
fn an_unreadable_account_folder_fails_the_list_instead_of_looking_empty() {
    let (default, _, project) = two_folders();
    let accounts: Labelled = vec![("Work".to_owned(), Box::new(Unreadable))];

    let error = list_all(&default, &accounts, &query(&project, 10, None)).unwrap_err();

    assert_eq!(
        error,
        SessionError::Unreadable("PermissionDenied".to_owned())
    );
}
