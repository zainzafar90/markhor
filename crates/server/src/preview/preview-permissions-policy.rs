/* the engine refuses capture in every frame, whatever a script does */
const NO_CAPTURE: [&str; 3] = ["camera=()", "microphone=()", "display-capture=()"];
const CAPTURE_NAMES: [&str; 3] = ["camera", "microphone", "display-capture"];

/* top-level commas only; None when quotes or parentheses do not close */
fn members(header: &str) -> Option<Vec<&str>> {
    let (mut found, mut depth, mut quoted, mut from) = (Vec::new(), 0_u32, false, 0);

    for (at, byte) in header.bytes().enumerate() {
        match byte {
            b'"' => quoted = !quoted,
            b'(' if !quoted => depth += 1,
            b')' if !quoted => depth = depth.checked_sub(1)?,
            b',' if !quoted && depth == 0 => {
                found.push(&header[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }

    found.push(&header[from..]);
    (!quoted && depth == 0).then_some(found)
}

fn is_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.' | '*')
        })
}

fn is_item(item: &str) -> bool {
    let quoted = item.len() >= 2 && item.starts_with('"') && item.ends_with('"');

    match quoted {
        true => !item[1..item.len() - 1].contains('"'),
        false => {
            !item.is_empty()
                && item.chars().all(|c| {
                    c.is_ascii_alphanumeric() || matches!(c, '*' | '.' | '_' | ':' | '/' | '-')
                })
        }
    }
}

/* a quoted item may hold spaces, so split on spaces outside quotes */
fn items(inner: &str) -> Vec<&str> {
    let (mut found, mut quoted, mut from) = (Vec::new(), false, 0);

    for (at, byte) in inner.bytes().enumerate() {
        match byte {
            b'"' => quoted = !quoted,
            b' ' if !quoted => {
                found.push(&inner[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }

    found.push(&inner[from..]);
    found.retain(|item| !item.is_empty());
    found
}

/* name=value with an allowlist of * , a token, a string or a parenthesised list of them */
fn is_valid(member: &str) -> bool {
    let Some((name, value)) = member.split_once('=') else {
        return false;
    };

    if !is_name(name) {
        return false;
    }

    match value
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
    {
        Some(inner) => items(inner).iter().all(|item| is_item(item)),
        None => is_item(value),
    }
}

fn is_capture(member: &str) -> bool {
    let name = member.split('=').next().unwrap_or_default();

    CAPTURE_NAMES.contains(&name)
}

/* the dev server's own directives stay when all of them parse; else only our denial is sent */
pub fn with_no_capture(upstream: &[&str]) -> String {
    let parsed: Option<Vec<&str>> = upstream
        .iter()
        .map(|header| members(header))
        .collect::<Option<Vec<_>>>()
        .map(|each| each.into_iter().flatten().map(str::trim).collect());
    let kept: Vec<&str> = match parsed {
        Some(members)
            if members
                .iter()
                .all(|member| member.is_empty() || is_valid(member)) =>
        {
            members
                .into_iter()
                .filter(|member| !member.is_empty() && !is_capture(member))
                .collect()
        }
        _ => Vec::new(),
    };

    kept.into_iter()
        .chain(NO_CAPTURE)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const DENIAL: &str = "camera=(), microphone=(), display-capture=()";

    #[test]
    fn unrelated_directives_survive_and_capture_ones_are_replaced() {
        assert_eq!(
            with_no_capture(&["geolocation=(), microphone=*", "payment=(self)"]),
            format!("geolocation=(), payment=(self), {DENIAL}")
        );
    }

    #[test]
    fn a_comma_inside_parentheses_or_quotes_does_not_split_a_member() {
        assert_eq!(
            with_no_capture(&[r#"geolocation=(self "https://a.example,b"), camera=*"#]),
            format!(r#"geolocation=(self "https://a.example,b"), {DENIAL}"#)
        );
    }

    #[test]
    fn no_upstream_header_gives_just_the_capture_denial() {
        assert_eq!(with_no_capture(&[]), DENIAL);
    }

    #[test]
    fn a_policy_that_does_not_parse_is_dropped_so_the_denial_stays_valid() {
        for bad in [
            "geolocation=(",
            "geolocation=)",
            r#"geolocation=("a"#,
            "Camera=*",
            "geolocation",
            "geolocation=(self))",
            "=()",
            "payment=(self), , x y=()",
            "x=(self \"a\"b)",
        ] {
            assert_eq!(with_no_capture(&[bad]), DENIAL, "{bad}");
        }
    }

    #[test]
    fn one_bad_header_drops_every_upstream_directive_not_just_itself() {
        assert_eq!(
            with_no_capture(&["payment=(self)", "geolocation=("]),
            DENIAL
        );
    }
}
