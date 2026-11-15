use super::*;
use crate::files::media_links::is_link_id;

fn target(chat: &str, path: &str) -> PageTarget {
    PageTarget {
        conversation_id: chat.to_owned(),
        path: PathBuf::from(path),
        folder: PathBuf::from("/work/site"),
    }
}

fn at(start: Instant, millis: u64) -> Instant {
    start + Duration::from_millis(millis)
}

#[test]
fn a_minted_link_is_128_random_bits_and_finds_its_page() {
    let links = PageLinks::default();
    let now = Instant::now();
    let first = links.mint(target("a", "index.html"), now).unwrap();
    let second = links.mint(target("a", "index.html"), now).unwrap();

    assert!(is_link_id(&first));
    assert_ne!(first, second);
    assert_eq!(links.find(&first, now), Some(target("a", "index.html")));
    assert_eq!(links.find("0123456789abcdef0123456789abcdef", now), None);
}

#[test]
fn reads_never_extend_a_link_but_a_renewal_does() {
    let links = PageLinks::default();
    let now = Instant::now();
    let read = links.mint(target("a", "a.html"), now).unwrap();
    let renewed = links.mint(target("a", "b.html"), now).unwrap();
    let half = now + LIFE / 2;

    assert!(links.find(&read, half).is_some());
    assert_eq!(
        links.renew(&renewed, half).map(|(_, left)| left),
        Some(LIFE)
    );
    assert_eq!(links.find(&read, now + LIFE), None);
    assert!(links.find(&renewed, now + LIFE).is_some());
    assert_eq!(links.renew(&read, now + LIFE), None);
}

#[test]
fn renewals_stop_at_the_max_life() {
    let links = PageLinks::default();
    let now = Instant::now();
    let id = links.mint(target("a", "a.html"), now).unwrap();
    let mut clock = now;

    while clock + LIFE < now + MAX_LIFE {
        clock += LIFE / 2;
        assert!(links.renew(&id, clock).is_some());
    }

    let (_, left) = links.renew(&id, clock).unwrap();

    assert!(left <= LIFE);
    assert_eq!(clock + left, now + MAX_LIFE);
    assert_eq!(links.find(&id, now + MAX_LIFE), None);
}

#[test]
fn a_full_chat_drops_its_own_soonest_link_first() {
    let links = PageLinks::default();
    let now = Instant::now();
    let other = links.mint(target("b", "b.html"), now).unwrap();
    let mut mine = Vec::new();

    for index in 0..MAX_PER_CHAT {
        mine.push(
            links
                .mint(target("a", "a.html"), at(now, 1 + index as u64))
                .unwrap(),
        );
    }

    links.renew(&mine[0], at(now, 50)).unwrap();

    let later = at(now, 100);
    let newest = links.mint(target("a", "a.html"), later).unwrap();

    assert!(links.find(&other, later).is_some());
    assert!(links.find(&mine[0], later).is_some());
    assert_eq!(links.find(&mine[1], later), None);
    assert!(links.find(&newest, later).is_some());
}

#[test]
fn the_map_is_bounded_and_drops_the_soonest_link_of_any_chat() {
    let links = PageLinks::default();
    let now = Instant::now();
    let first = links.mint(target("chat-0", "0.html"), now).unwrap();
    let second = links.mint(target("chat-1", "1.html"), at(now, 1)).unwrap();

    for index in 2..=MAX_LINKS {
        let chat = format!("chat-{index}");

        links
            .mint(target(&chat, "x.html"), at(now, index as u64))
            .unwrap();
    }

    let later = at(now, 1_000);

    assert_eq!(lock(&links.entries).len(), MAX_LINKS);
    assert_eq!(links.find(&first, later), None);
    assert!(links.find(&second, later).is_some());
}
