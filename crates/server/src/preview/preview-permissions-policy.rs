/* the engine refuses capture in every frame, whatever a script does */
const NO_CAPTURE: [&str; 3] = ["camera=()", "microphone=()", "display-capture=()"];
const CAPTURE_NAMES: [&str; 3] = ["camera", "microphone", "display-capture"];

/* top-level commas only; commas inside parentheses or quotes belong to a member */
fn members(header: &str) -> Vec<&str> {
    let (mut found, mut depth, mut quoted, mut from) = (Vec::new(), 0_u32, false, 0);

    for (at, byte) in header.bytes().enumerate() {
        match byte {
            b'"' => quoted = !quoted,
            b'(' if !quoted => depth += 1,
            b')' if !quoted => depth = depth.saturating_sub(1),
            b',' if !quoted && depth == 0 => {
                found.push(&header[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }

    found.push(&header[from..]);
    found
}

fn is_capture(member: &str) -> bool {
    let name = member.split('=').next().unwrap_or_default().trim();

    CAPTURE_NAMES
        .iter()
        .any(|capture| name.eq_ignore_ascii_case(capture))
}

/* the dev server's own directives stay; ours replace its capture ones */
pub fn with_no_capture(upstream: &[&str]) -> String {
    let kept = upstream
        .iter()
        .flat_map(|header| members(header))
        .map(str::trim)
        .filter(|member| !member.is_empty() && !is_capture(member));

    kept.chain(NO_CAPTURE).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unrelated_directives_survive_and_capture_ones_are_replaced() {
        assert_eq!(
            with_no_capture(&["geolocation=(), microphone=*", "payment=(self)"]),
            "geolocation=(), payment=(self), camera=(), microphone=(), display-capture=()"
        );
    }

    #[test]
    fn a_comma_inside_parentheses_or_quotes_does_not_split_a_member() {
        assert_eq!(
            with_no_capture(&[r#"geolocation=(self "https://a.example,b"), Camera=*"#]),
            r#"geolocation=(self "https://a.example,b"), camera=(), microphone=(), display-capture=()"#
        );
    }

    #[test]
    fn no_upstream_header_gives_just_the_capture_denial() {
        assert_eq!(
            with_no_capture(&[]),
            "camera=(), microphone=(), display-capture=()"
        );
    }
}
