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
        vec![(Harness::Claude, scan(folders, false))],
        &roots,
        &HashMap::new(),
    );

    assert_eq!(rows.len(), CANDIDATE_CAP);
    assert!(truncated);
    assert_eq!(rows[0].title, format!("p{CANDIDATE_CAP}"));
}
