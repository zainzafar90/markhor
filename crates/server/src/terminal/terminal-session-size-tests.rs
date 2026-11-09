use crate::terminal::test_rig::start;

fn size(rig: &crate::terminal::test_rig::Rig) -> (u16, u16) {
    let info = rig.session.info();

    (info.cols, info.rows)
}

#[tokio::test]
async fn the_pty_takes_the_smallest_attached_viewer_on_each_axis() {
    let rig = start();
    let wide = rig.session.attach("wide");
    let narrow = rig.session.attach("narrow");

    rig.session.resize_for("wide", 200, 20).unwrap();
    rig.session.resize_for("narrow", 90, 50).unwrap();

    assert_eq!(size(&rig), (90, 20));

    drop(narrow);
    assert_eq!(size(&rig), (200, 20));
    drop(wide);
}

#[tokio::test]
async fn an_unattached_caller_cannot_resize_an_attached_terminal() {
    let rig = start();
    let viewer = rig.session.attach("phone");

    rig.session.resize_for("phone", 60, 30).unwrap();
    rig.session.resize_for("stranger", 300, 100).unwrap();

    assert_eq!(size(&rig), (60, 30));
    drop(viewer);
}

#[tokio::test]
async fn an_unattached_caller_sizes_a_terminal_nobody_has_sized() {
    let rig = start();
    let silent = rig.session.attach("silent");

    rig.session.resize_for("stranger", 120, 40).unwrap();

    assert_eq!(size(&rig), (120, 40));
    drop(silent);
}

#[tokio::test]
async fn two_streams_of_one_client_are_one_viewer() {
    let rig = start();
    let first = rig.session.attach("laptop");
    let second = rig.session.attach("laptop");

    rig.session.resize_for("laptop", 100, 30).unwrap();
    drop(first);
    rig.session.resize_for("laptop", 110, 35).unwrap();

    assert_eq!(size(&rig), (110, 35));

    drop(second);
    rig.session.resize_for("stranger", 70, 20).unwrap();
    assert_eq!(size(&rig), (70, 20));
}

#[tokio::test]
async fn the_info_counts_each_watching_client_once() {
    let rig = start();
    let first = rig.session.attach("laptop");
    let again = rig.session.attach("laptop");
    let phone = rig.session.attach("phone");

    assert_eq!(rig.session.info().viewers, 2);

    drop(phone);
    assert_eq!(rig.session.info().viewers, 1);
    drop(first);
    drop(again);
    assert_eq!(rig.session.info().viewers, 0);
}
