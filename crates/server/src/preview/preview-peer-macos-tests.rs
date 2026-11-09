#[test]
fn an_fd_reused_by_a_file_since_the_listing_is_skipped() {
    assert!(super::gone(&std::io::Error::from_raw_os_error(
        libc::ENOTSOCK
    )));
}

#[test]
fn every_child_is_listed_not_a_quarter_of_them() {
    let mut kids: Vec<_> = (0..5)
        .map(|_| {
            std::process::Command::new("sleep")
                .arg("5")
                .spawn()
                .unwrap()
        })
        .collect();
    let found = super::children(std::process::id().try_into().unwrap()).unwrap();

    for kid in &mut kids {
        kid.kill().unwrap();
        kid.wait().unwrap();
    }

    for kid in &kids {
        assert!(found.contains(&i32::try_from(kid.id()).unwrap()));
    }
}

#[test]
fn the_mirror_is_the_size_the_kernel_returns() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let fd = std::os::fd::AsRawFd::as_raw_fd(&listener);
    let info = super::socket_info(std::process::id().try_into().unwrap(), fd)
        .unwrap()
        .unwrap();

    assert_eq!(info.psi.kind, super::SOCKINFO_TCP);
    assert_eq!(super::tcp(&info).unwrap().state, super::TCPS_LISTEN);
}
