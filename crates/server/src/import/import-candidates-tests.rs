use markhor_adapter_fake::{FakeSession, FakeSessions};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::{SessionReadiness, SessionRow};
use markhor_contract::session_scan::SessionFolder;

use super::*;

fn folder(path: &Path, sessions: u64, last_active_ms: u64) -> SessionFolder {
    SessionFolder {
        path: path.to_string_lossy().into_owned(),
        sessions,
        last_active_ms,
    }
}

fn scan(folders: Vec<SessionFolder>, truncated: bool) -> FolderScan {
    FolderScan { folders, truncated }
}

#[test]
fn one_folder_seen_by_two_agents_is_one_candidate() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(dir.path()).unwrap();
    let roots = WorkspaceRoots::resolve(&home, None).unwrap();
    let (app, site) = (home.join("app"), home.join("site"));

    std::fs::create_dir_all(&app).unwrap();
    std::fs::create_dir_all(&site).unwrap();
    std::os::unix::fs::symlink(&app, home.join("app-link")).unwrap();

    let id = ProjectId::new_v7();
    let projects = HashMap::from([(app.to_string_lossy().into_owned(), id)]);
    let scans = vec![
        (
            Harness::Claude,
            DEFAULT_ACCOUNT.to_owned(),
            scan(
                vec![
                    folder(&app, 2, 100),
                    folder(&site, 1, 50),
                    folder(&home.join("gone"), 9, 999),
                    folder(outside.path(), 9, 999),
                ],
                true,
            ),
        ),
        (
            Harness::Codex,
            DEFAULT_ACCOUNT.to_owned(),
            scan(vec![folder(&home.join("app-link"), 1, 200)], false),
        ),
    ];
    let (rows, truncated) = merge_candidates(scans, &roots, &projects);

    assert!(truncated);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].path, app.to_string_lossy());
    assert_eq!(rows[0].title, "app");
    assert_eq!(rows[0].harnesses, [Harness::Claude, Harness::Codex]);
    assert_eq!((rows[0].sessions, rows[0].last_active_ms), (3, 200));
    assert_eq!(rows[0].project_id, Some(id));
    assert_eq!(rows[1].project_id, None);
}

#[test]
fn rows_past_the_cap_are_dropped_and_flagged() {
    let dir = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(dir.path()).unwrap();
    let roots = WorkspaceRoots::resolve(&home, None).unwrap();
    let folders: Vec<SessionFolder> = (0..CANDIDATE_CAP + 1)
        .map(|at| {
            let path = home.join(format!("p{at}"));

            std::fs::create_dir_all(&path).unwrap();

            folder(&path, 1, at as u64)
        })
        .collect();
    let (rows, truncated) = merge_candidates(
        vec![(
            Harness::Claude,
            DEFAULT_ACCOUNT.to_owned(),
            scan(folders, false),
        )],
        &roots,
        &HashMap::new(),
    );

    assert_eq!(rows.len(), CANDIDATE_CAP);
    assert!(truncated);
    assert_eq!(rows[0].title, format!("p{CANDIDATE_CAP}"));
}

fn fake_with(folders: &[(&Path, u64)]) -> FakeSessions {
    let store = FakeSessions::default();

    for (at, (path, modified)) in folders.iter().enumerate() {
        store.add(FakeSession {
            row: SessionRow {
                native_session_id: NativeSessionId(format!("s{at}")),
                title: String::new(),
                preview: None,
                modified_ms: *modified,
                size_bytes: 1,
                maybe_open: false,
                readiness: SessionReadiness::Ready,
                conversation_id: None,
                account: None,
            },
            folder: path.to_path_buf(),
            tail: Err(SessionError::NotFound),
        });
    }

    store
}

#[test]
fn every_account_folder_is_scanned_and_each_candidate_names_its_accounts() {
    let dir = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(dir.path()).unwrap();
    let roots = WorkspaceRoots::resolve(&home, None).unwrap();
    let (shared, only_work, only_home) = (home.join("shared"), home.join("work"), home.join("own"));

    for folder in [&shared, &only_work, &only_home] {
        std::fs::create_dir_all(folder).unwrap();
    }

    let default = fake_with(&[(&shared, 10), (&only_home, 5)]);
    let accounts: Vec<(String, Box<dyn SessionStore>)> = vec![
        (
            "Work".to_owned(),
            Box::new(fake_with(&[(&shared, 30), (&only_work, 20)])),
        ),
        ("Spare".to_owned(), Box::new(fake_with(&[(&only_work, 1)]))),
    ];
    let scans: Vec<_> = scan_sources(&default, &accounts)
        .unwrap()
        .into_iter()
        .map(|(label, scan)| (Harness::Claude, label, scan))
        .collect();
    let (rows, _) = merge_candidates(scans, &roots, &HashMap::new());
    let named: Vec<_> = rows
        .iter()
        .map(|row| (row.title.as_str(), row.sessions, row.accounts.clone()))
        .collect();

    assert_eq!(
        named,
        [
            ("shared", 2, vec!["Default".to_owned(), "Work".to_owned()]),
            ("work", 2, vec!["Work".to_owned(), "Spare".to_owned()]),
            ("own", 1, vec!["Default".to_owned()]),
        ]
    );
}
