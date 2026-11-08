/* ported from T3 Code (MIT): apps/server/src/provider/antigravityAuthSupport.ts */
use crate::acp_sign_in_query::{pairs, single};

pub const LINK_MARKER: &str = "MARKHOR_AUTH_URL ";
/* no colon or %s inside the script */
pub const BROWSER_HELPER: &str = r#"/bin/sh -c 'echo "MARKHOR_AUTH_URL $0" >&2' %s"#;
const STDOUT_PREFIX: &str = "Open the following link to authenticate the ACP server: ";
const AUTH_ORIGIN_PATH: &str = "https://accounts.google.com/o/oauth2/v2/auth?";
const LOOPBACK: &str = "http://127.0.0.1:";
const MAX_URL: usize = 16_384;
const MAX_STATE: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignInLink {
    pub authorization_url: String,
    /* http://127.0.0.1:<port>/ */
    pub redirect_uri: String,
    pub state: String,
}

pub fn clean_text(text: &str) -> bool {
    text.len() <= MAX_URL && text.bytes().all(|byte| (0x21..=0x7e).contains(&byte))
}

/* the loopback root the agent listens on */
fn loopback_root(uri: &str) -> Option<&str> {
    let port = uri.strip_prefix(LOOPBACK)?.strip_suffix('/')?;
    let valid = !port.is_empty()
        && !port.starts_with('0')
        && port.bytes().all(|byte| byte.is_ascii_digit())
        && port.parse::<u16>().is_ok_and(|number| number >= 1024);

    valid.then_some(uri)
}

/* Google's consent page, loopback return only */
pub fn parse_authorization_url(text: &str) -> Option<SignInLink> {
    if !clean_text(text) || text.contains('#') {
        return None;
    }

    let query = text.strip_prefix(AUTH_ORIGIN_PATH)?;
    let found = pairs(query)?;
    let state = single(&found, "state").filter(|state| state.len() <= MAX_STATE)?;
    let redirect = single(&found, "redirect_uri")?;

    if single(&found, "response_type")? != "code" {
        return None;
    }

    Some(SignInLink {
        authorization_url: text.to_owned(),
        redirect_uri: loopback_root(&redirect)?.to_owned(),
        state,
    })
}

/* the browser helper's stderr line */
pub fn link_in_line(line: &str) -> Option<SignInLink> {
    parse_authorization_url(line.trim_end().strip_prefix(LINK_MARKER)?)
}

/* agy prints this line on the protocol stream */
pub fn link_in_stdout_line(line: &str) -> Option<SignInLink> {
    parse_authorization_url(line.trim_end().strip_prefix(STDOUT_PREFIX)?)
}

#[cfg(test)]
#[path = "acp-sign-in-link-tests.rs"]
mod tests;
