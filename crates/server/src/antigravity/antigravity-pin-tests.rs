use super::*;

#[test]
fn every_pin_is_a_google_https_zip_with_a_sha256() {
    for build in &BUILDS {
        let pin = pin_for(build.os, build.arch).unwrap();

        assert!(pin.url.starts_with("https://dl.google.com/agy-extensions/"));
        assert!(pin.url.ends_with(".zip"));
        assert!(pin.url.contains(&pin.version));
        assert_eq!(pin.sha256.len(), 64);
        assert!(pin.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}

#[test]
fn an_unpinned_platform_is_refused_by_name() {
    let error = pin_for("windows", "x86_64").unwrap_err();

    assert_eq!(
        error.to_string(),
        "no Antigravity ACP server is pinned for windows x86_64"
    );
    assert!(pin_for("macos", "riscv64").is_err());
}

#[test]
fn only_linux_gets_the_empty_uid_argument() {
    assert_eq!(launch_args("linux"), ["--uid="]);
    assert!(launch_args("macos").is_empty());
}
