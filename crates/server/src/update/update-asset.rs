/* the names scripts/release/release.sh publishes */
pub fn asset_for(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("macos", _) => Some("markhor-macos-universal.tar.gz"),
        ("linux", "x86_64") => Some("markhor-linux-x86_64.tar.gz"),
        ("linux", "aarch64") => Some("markhor-linux-aarch64.tar.gz"),
        _ => None,
    }
}

pub fn this_asset() -> Option<&'static str> {
    asset_for(std::env::consts::OS, std::env::consts::ARCH)
}

/* shasum line: "<64 hex>  <asset>" naming this asset */
pub fn parse_checksum(text: &str, asset: &str) -> Option<String> {
    let mut words = text.split_whitespace();
    let digest = words.next()?;
    let named = words.next()?.trim_start_matches('*');
    let is_hex = digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit());

    if !is_hex || named != asset || words.next().is_some() {
        return None;
    }

    Some(digest.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    #[test]
    fn each_platform_gets_its_own_package() {
        assert_eq!(
            asset_for("macos", "aarch64"),
            Some("markhor-macos-universal.tar.gz")
        );
        assert_eq!(
            asset_for("macos", "x86_64"),
            Some("markhor-macos-universal.tar.gz")
        );
        assert_eq!(
            asset_for("linux", "x86_64"),
            Some("markhor-linux-x86_64.tar.gz")
        );
        assert_eq!(
            asset_for("linux", "aarch64"),
            Some("markhor-linux-aarch64.tar.gz")
        );
        assert_eq!(asset_for("linux", "riscv64"), None);
        assert_eq!(asset_for("windows", "x86_64"), None);
    }

    #[test]
    fn the_shasum_line_for_this_asset_gives_its_digest() {
        let asset = "markhor-linux-x86_64.tar.gz";

        assert_eq!(
            parse_checksum(&format!("{DIGEST}  {asset}\n"), asset).as_deref(),
            Some(DIGEST)
        );
        assert_eq!(
            parse_checksum(&format!("{}  {asset}", DIGEST.to_uppercase()), asset).as_deref(),
            Some(DIGEST)
        );
        assert_eq!(
            parse_checksum(&format!("{DIGEST} *{asset}"), asset).as_deref(),
            Some(DIGEST)
        );
    }

    #[test]
    fn a_checksum_for_another_file_or_a_bad_digest_is_refused() {
        let asset = "markhor-linux-x86_64.tar.gz";

        for text in [
            format!("{DIGEST}  markhor-linux-aarch64.tar.gz"),
            format!("{}  {asset}", &DIGEST[1..]),
            format!("{}z  {asset}", &DIGEST[1..]),
            format!("{DIGEST}  {asset}\n{DIGEST}  other"),
            DIGEST.to_owned(),
            String::new(),
            "<html>Not Found</html>".to_owned(),
        ] {
            assert_eq!(parse_checksum(&text, asset), None, "{text}");
        }
    }
}
