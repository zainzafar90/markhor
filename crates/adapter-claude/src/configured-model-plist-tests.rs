use super::*;

#[test]
fn the_mdm_plist_beats_managed_files_and_user_settings() {
    let plist = Path::new("/mdm/x.plist");
    let roots = SettingsRoots {
        managed: Path::new("/m"),
        plist: Some(plist),
        user: Some(Path::new("/u")),
        cwd: Path::new("/w"),
    };
    let files = settings_files(&roots);

    assert_eq!(files[0], Path::new("/u/remote-settings.json"));
    assert_eq!(files[1], plist);
    assert_eq!(files[2], Path::new("/m/managed-settings.json"));
}
