use super::*;

#[test]
fn a_teams_reply_keeps_slug_and_name_and_drops_bad_slugs() {
    let text = r#"[{"slug":"core","name":"Core team","id":1},{"slug":"Bad Slug","name":"x"},{"slug":"ops"}]"#;
    let teams = parse_teams(text).unwrap();

    assert_eq!(teams.len(), 2);
    assert_eq!(teams[0].slug, "core");
    assert_eq!(teams[0].name, "Core team");
    assert_eq!(teams[1].name, "ops");
}

#[test]
fn the_list_is_capped_and_garbage_is_unreadable() {
    let many: Vec<String> = (0..150)
        .map(|n| format!(r#"{{"slug":"t{n}","name":"T"}}"#))
        .collect();

    assert_eq!(
        parse_teams(&format!("[{}]", many.join(","))).unwrap().len(),
        100
    );
    assert!(parse_teams("{\"message\":\"x\"}").is_err());
}

#[test]
fn a_404_or_403_is_no_teams_but_a_rate_limit_is_not() {
    assert!(no_teams("gh: Not Found (HTTP 404)"));
    assert!(no_teams(
        "gh: Resource not accessible by integration (HTTP 403)"
    ));
    assert!(!no_teams("gh: API rate limit exceeded (HTTP 403)"));
    assert!(!no_teams("gh: Bad gateway (HTTP 502)"));
}

#[test]
fn the_org_is_the_repo_owner() {
    assert_eq!(org_of("acme/site"), "acme");
}
