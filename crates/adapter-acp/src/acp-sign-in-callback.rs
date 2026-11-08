/* ported from T3 Code (MIT): apps/server/src/provider/antigravityCallback.ts */
use crate::acp_sign_in_link::{SignInLink, clean_text};
use crate::acp_sign_in_query::{count, pairs, single};

const GOOGLE_ISSUER: &str = "https://accounts.google.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CallbackRefusal {
    #[error("Paste the complete redirect URL from the Google sign-in page.")]
    Malformed,
    #[error("This redirect URL does not belong to the current sign-in.")]
    NotThisSignIn,
    #[error("The redirect URL must contain one Google sign-in response.")]
    NotAResponse,
    #[error("The redirect URL is not a Google sign-in response.")]
    NotGoogle,
}

/* what is sent to the agent's loopback listener */
#[derive(Debug, PartialEq, Eq)]
pub struct Callback {
    pub port: u16,
    pub target: String,
}

fn port_of(redirect_uri: &str) -> Option<u16> {
    let (_, port) = redirect_uri.trim_end_matches('/').rsplit_once(':')?;

    port.parse().ok()
}

/* one response: a code or a denial */
fn is_one_response(found: &[(String, String)]) -> bool {
    let code = count(found, "code") == 1 && single(found, "code").is_some();
    let error = count(found, "error") == 1 && single(found, "error").is_some();

    (code && count(found, "error") == 0) || (error && count(found, "code") == 0)
}

pub fn check_callback(pending: &SignInLink, pasted: &str) -> Result<Callback, CallbackRefusal> {
    let pasted = pasted.trim();

    if !clean_text(pasted) {
        return Err(CallbackRefusal::Malformed);
    }

    if pasted.contains('#') {
        return Err(CallbackRefusal::NotThisSignIn);
    }

    let rest = pasted
        .strip_prefix(pending.redirect_uri.as_str())
        .ok_or(CallbackRefusal::NotThisSignIn)?;
    let query = rest
        .strip_prefix('?')
        .ok_or(CallbackRefusal::NotThisSignIn)?;
    let found = pairs(query).ok_or(CallbackRefusal::Malformed)?;

    if count(&found, "state") != 1 || single(&found, "state").as_deref() != Some(&pending.state) {
        return Err(CallbackRefusal::NotThisSignIn);
    }

    if !is_one_response(&found) {
        return Err(CallbackRefusal::NotAResponse);
    }

    let issuer_ok = match count(&found, "iss") {
        0 => true,
        1 => single(&found, "iss").as_deref() == Some(GOOGLE_ISSUER),
        _ => false,
    };

    if !issuer_ok {
        return Err(CallbackRefusal::NotGoogle);
    }

    Ok(Callback {
        port: port_of(&pending.redirect_uri).ok_or(CallbackRefusal::NotThisSignIn)?,
        target: format!("/?{query}"),
    })
}

#[cfg(test)]
#[path = "acp-sign-in-callback-tests.rs"]
mod tests;
