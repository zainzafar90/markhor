/* the engine refuses capture in every frame, whatever a script does */
const NO_CAPTURE: [&str; 3] = ["camera=()", "microphone=()", "display-capture=()"];
const CAPTURE_NAMES: [&str; 3] = ["camera", "microphone", "display-capture"];

/* top-level commas only; None when quotes or parentheses do not close */
fn members(header: &str) -> Option<Vec<&str>> {
    let (mut found, mut depth, mut quoted, mut from) = (Vec::new(), 0_u32, false, 0);
    let mut escaped = false;

    for (at, byte) in header.bytes().enumerate() {
        if std::mem::take(&mut escaped) {
            continue;
        }

        match byte {
            b'\\' if quoted => escaped = true,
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
        true => is_string(&item[1..item.len() - 1]),
        false => {
            !item.is_empty()
                && item.chars().all(|c| {
                    c.is_ascii_alphanumeric() || matches!(c, '*' | '.' | '_' | ':' | '/' | '-')
                })
        }
    }
}

/* printable ASCII; only \" and \\ may be escaped */
fn is_string(body: &str) -> bool {
    let mut escaped = false;

    for byte in body.bytes() {
        if !(0x20..=0x7e).contains(&byte) {
            return false;
        }

        match (escaped, byte) {
            (true, b'"' | b'\\') => escaped = false,
            (true, _) | (false, b'"') => return false,
            (false, b'\\') => escaped = true,
            (false, _) => {}
        }
    }

    !escaped
}

/* a quoted item may hold spaces, so split on spaces outside quotes */
fn items(inner: &str) -> Vec<&str> {
    let (mut found, mut quoted, mut from) = (Vec::new(), false, 0);
    let mut escaped = false;

    for (at, byte) in inner.bytes().enumerate() {
        if std::mem::take(&mut escaped) {
            continue;
        }

        match byte {
            b'\\' if quoted => escaped = true,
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
#[path = "preview-permissions-policy-tests.rs"]
mod tests;
