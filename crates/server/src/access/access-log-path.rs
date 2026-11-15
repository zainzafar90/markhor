/* page link ids are credentials; logs get the template */
pub fn logged_path(path: &str) -> String {
    let mut previous = "";
    let mut parts = Vec::new();

    for (index, part) in path.split('/').enumerate() {
        let follows_page = previous == "pages" || (index == 2 && previous == "page");

        parts.push(if follows_page && !part.is_empty() {
            "{id}"
        } else {
            part
        });
        previous = part;
    }

    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::logged_path;

    const ID: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn page_link_ids_never_reach_a_log() {
        for (path, logged) in [
            (format!("/v1/pages/{ID}/renew"), "/v1/pages/{id}/renew"),
            (format!("/page/{ID}"), "/page/{id}"),
            (format!("/page/{ID}/content"), "/page/{id}/content"),
            (
                format!("/v1/peers/mac/pages/{ID}/renew"),
                "/v1/peers/mac/pages/{id}/renew",
            ),
            ("/v1/pages/nope".to_owned(), "/v1/pages/{id}"),
        ] {
            assert_eq!(logged_path(&path), logged);
        }
    }

    #[test]
    fn other_paths_stay_readable() {
        for path in [
            "/v1/conversations/abc/pages",
            "/v1/conversations/abc/pages/",
            "/v1/environment",
            "/page",
            "/x/page/y",
            "/",
            "",
        ] {
            assert_eq!(logged_path(path), path);
        }
    }
}
