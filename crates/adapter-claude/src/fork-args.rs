use markhor_contract::adapter::TurnRequest;

/* a new session forks the old one; the old file is never edited */
pub fn fork_args(request: &TurnRequest) -> Vec<String> {
    let Some(cut) = request.cut.as_ref().filter(|_| request.resume) else {
        return Vec::new();
    };
    let mut args = vec![
        "--fork-session".to_owned(),
        "--session-id".to_owned(),
        cut.new_session_id.0.clone(),
    ];

    if let Some(point) = &cut.keep_until {
        args.extend(["--resume-session-at".to_owned(), point.clone()]);
    }

    if let (true, Some(run)) = (cut.single, cut.drops_run) {
        args.extend(["--resume-drops-turn".to_owned(), run.to_string()]);
    }

    args
}
