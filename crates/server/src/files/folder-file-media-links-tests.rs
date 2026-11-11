use super::*;

fn target(path: &str) -> MediaTarget {
    MediaTarget {
        conversation_id: "chat".to_owned(),
        path: path.to_owned(),
        root_id: None,
        real_file: (1, 2),
    }
}

#[test]
fn a_minted_link_is_128_random_bits_and_finds_its_file() {
    let links = MediaLinks::default();
    let now = Instant::now();
    let first = links.mint(target("a.mp3"), now).unwrap();
    let second = links.mint(target("a.mp3"), now).unwrap();

    assert!(is_link_id(&first));
    assert_ne!(first, second);
    assert_eq!(links.find(&first, now), Some(target("a.mp3")));
    assert_eq!(links.find("0123456789abcdef0123456789abcdef", now), None);
}

#[test]
fn an_unused_link_expires_but_reads_keep_it_alive_until_max_life() {
    let links = MediaLinks::default();
    let now = Instant::now();
    let idle = links.mint(target("a.mp3"), now).unwrap();
    let playing = links.mint(target("b.mp4"), now).unwrap();
    let mut clock = now;

    while clock < now + MAX_LIFE - IDLE {
        clock += IDLE / 2;
        assert!(links.find(&playing, clock).is_some());
    }

    assert_eq!(links.find(&idle, now + IDLE), None);
    assert_eq!(links.find(&playing, now + MAX_LIFE), None);
}

#[test]
fn the_map_is_bounded_and_drops_the_stalest_link() {
    let links = MediaLinks::default();
    let now = Instant::now();
    let first = links.mint(target("0.mp3"), now).unwrap();

    for index in 1..=MAX_LINKS {
        let at = now + Duration::from_millis(index as u64);

        links.mint(target(&format!("{index}.mp3")), at).unwrap();
    }

    assert_eq!(lock(&links.entries).len(), MAX_LINKS);
    assert_eq!(links.find(&first, now + Duration::from_secs(1)), None);
}

#[test]
fn only_lowercase_hex_of_the_right_length_is_an_id() {
    assert!(is_link_id("0123456789abcdef0123456789abcdef"));

    for bad in [
        "",
        "0123456789ABCDEF0123456789ABCDEF",
        "0123456789abcdef0123456789abcde",
        "../0123456789abcdef0123456789ab",
    ] {
        assert!(!is_link_id(bad), "{bad}");
    }
}
