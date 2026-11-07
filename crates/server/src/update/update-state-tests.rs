use super::*;

const ASSET: Option<&str> = Some("markhor-linux-x86_64.tar.gz");

fn available() -> Release {
    Release::Available {
        latest: "v0.2.0".into(),
        notes_url: "https://github.com/zainzafar90/markhor-releases/releases/tag/v0.2.0".into(),
        checked_at_unix: 1,
    }
}

#[test]
fn a_newer_release_with_no_running_chats_installs() {
    assert_eq!(
        install_refusal(&available(), &Install::Idle, ASSET, 0),
        None
    );

    let failed = Install::Failed {
        message: "download failed".into(),
    };

    assert_eq!(install_refusal(&available(), &failed, ASSET, 0), None);
}

#[test]
fn running_chats_refuse_the_update_and_say_how_many() {
    assert_eq!(
        install_refusal(&available(), &Install::Idle, ASSET, 1),
        Some(Refusal::RunsActive(1))
    );
    assert_eq!(
        install_refusal(&available(), &Install::Idle, ASSET, 3),
        Some(Refusal::RunsActive(3))
    );
    assert!(
        Refusal::RunsActive(1)
            .message()
            .starts_with("A chat is still running")
    );
    assert!(
        Refusal::RunsActive(3)
            .message()
            .starts_with("3 chats are still running")
    );
}

#[test]
fn source_builds_never_install() {
    assert_eq!(
        install_refusal(&Release::SourceBuild, &Install::Idle, ASSET, 0),
        Some(Refusal::SourceBuild)
    );
}

#[test]
fn only_an_available_release_installs() {
    let up_to_date = Release::UpToDate {
        latest: "v0.1.0".into(),
        checked_at_unix: 1,
    };

    for release in [
        Release::Unchecked,
        up_to_date,
        Release::CheckFailed { checked_at_unix: 1 },
    ] {
        assert_eq!(
            install_refusal(&release, &Install::Idle, ASSET, 0),
            Some(Refusal::NothingNewer)
        );
    }
}

#[test]
fn a_second_update_or_a_missing_package_is_refused() {
    let downloading = Install::Downloading {
        target: "v0.2.0".into(),
    };
    let restarting = Install::Restarting {
        target: "v0.2.0".into(),
    };

    assert_eq!(
        install_refusal(&available(), &downloading, ASSET, 0),
        Some(Refusal::Busy)
    );
    assert_eq!(
        install_refusal(&available(), &restarting, ASSET, 0),
        Some(Refusal::Busy)
    );
    assert_eq!(
        install_refusal(&available(), &Install::Idle, None, 0),
        Some(Refusal::NoPackage)
    );
}
