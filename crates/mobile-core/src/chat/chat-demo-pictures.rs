const LANDSCAPE: [&[u8]; 6] = [
    include_bytes!("../demo/demo-picture-0.png"),
    include_bytes!("../demo/demo-picture-1.png"),
    include_bytes!("../demo/demo-picture-2.png"),
    include_bytes!("../demo/demo-picture-3.png"),
    include_bytes!("../demo/demo-picture-4.png"),
    include_bytes!("../demo/demo-picture-5.png"),
];
const TALL: &[u8] = include_bytes!("../demo/demo-picture-tall.png");
const SMALL: &[u8] = include_bytes!("../demo/demo-picture-small.png");

/* the last digit of a demo id picks the picture */
pub fn attachment_picture(id: &str) -> Option<&'static [u8]> {
    let digit = id.strip_prefix("demo-")?.chars().last()?.to_digit(10)?;

    LANDSCAPE.get(digit as usize % LANDSCAPE.len()).copied()
}

pub fn project_picture(path: &str, fallback: &'static [u8]) -> &'static [u8] {
    if path.contains("tall") {
        TALL
    } else if path.contains("small") {
        SMALL
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_ids_pick_a_picture_and_real_ids_none() {
        assert_ne!(
            attachment_picture("demo-sent-0"),
            attachment_picture("demo-sent-1")
        );
        assert!(attachment_picture("demo-step-image-4").is_some());
        assert!(attachment_picture("a").is_none());
        assert!(attachment_picture("demo-notes").is_none());
    }

    #[test]
    fn tall_and_small_paths_have_their_own_pictures() {
        let shot: &'static [u8] = &[1];

        assert_eq!(project_picture("shots/settings.png", shot), shot);
        assert_ne!(project_picture("shots/long-tall.png", shot), shot);
        assert_ne!(project_picture("shots/badge-small.png", shot), shot);
    }
}
