use reqwest::{Client, Response};
use zenro_contract::device::{PairClaim, PairedDevice};

use crate::ffi::ffi_error::CoreError;
use crate::pair::pair_link::PairTarget;
use crate::wire::wire_http::{REQUEST_TIMEOUT, network_reason};

const MAX_REPLY_BYTES: usize = 65_536;
const NEED_CREDENTIAL: &str = "Paste a pairing link containing #pair= or #token=.";

fn refused(status: u16) -> CoreError {
    CoreError::Rejected {
        status,
        code: "pair_refused".to_owned(),
        message: format!("The server refused pairing (HTTP {status})."),
        retry_after_ms: None,
    }
}

fn no_reply(error: reqwest::Error) -> CoreError {
    tracing::warn!(reason = %network_reason(error), "pairing got no reply");

    CoreError::Offline {
        reason: "No reply from the pairing server. The pairing outcome may be unknown.".to_owned(),
    }
}

fn checked(response: Result<Response, reqwest::Error>) -> Result<Response, CoreError> {
    let response = response.map_err(no_reply)?;
    let status = response.status();

    if !status.is_success() {
        return Err(refused(status.as_u16()));
    }

    Ok(response)
}

pub fn parse_claim_reply(bytes: &[u8]) -> Result<String, CoreError> {
    let paired: PairedDevice =
        serde_json::from_slice(bytes).map_err(|_| CoreError::invalid("Invalid pairing reply."))?;

    if paired.token.trim().is_empty() {
        return Err(CoreError::invalid(
            "The server returned an empty pairing token.",
        ));
    }

    Ok(paired.token)
}

async fn read_claim_reply(mut response: Response) -> Result<String, CoreError> {
    let mut bytes = Vec::new();

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| CoreError::invalid("Incomplete pairing reply."))?
    {
        if bytes.len() + chunk.len() > MAX_REPLY_BYTES {
            return Err(CoreError::invalid("Pairing reply is too large."));
        }

        bytes.extend_from_slice(&chunk);
    }

    parse_claim_reply(&bytes)
}

fn fragment_value(target: &PairTarget, key: &str) -> Option<String> {
    let fragment = target.url.fragment().unwrap_or_default();

    url::form_urlencoded::parse(fragment.as_bytes())
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub fn credentials(target: &PairTarget) -> Vec<String> {
    ["pair", "token"]
        .iter()
        .filter_map(|key| fragment_value(target, key))
        .collect()
}

pub async fn claim(target: &PairTarget, client: &Client) -> Result<String, CoreError> {
    if !target.carries_credential {
        return Err(CoreError::invalid(NEED_CREDENTIAL));
    }

    if let Some(code) = fragment_value(target, "pair") {
        let body = serde_json::to_string(&PairClaim { code })
            .map_err(|_| CoreError::internal("pair claim encoding"))?;
        let response = client
            .post(format!("{}/v1/pair", target.origin))
            .header("Content-Type", "application/json")
            .body(body)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await;

        return read_claim_reply(checked(response)?).await;
    }

    let token =
        fragment_value(target, "token").ok_or_else(|| CoreError::invalid(NEED_CREDENTIAL))?;
    let response = client
        .get(format!("{}/v1/environment", target.origin))
        .bearer_auth(&token)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await;

    checked(response)?;

    Ok(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAIRED: &str = r#"{"environment_id":"00000000-0000-4000-8000-000000000001","device_id":"phone","token":"claimed"}"#;

    #[test]
    fn a_valid_claim_reply_yields_the_token() {
        assert_eq!(parse_claim_reply(PAIRED.as_bytes()).unwrap(), "claimed");
    }

    #[test]
    fn malformed_and_empty_tokens_are_refused() {
        for body in [
            "{}".to_owned(),
            "not json".to_owned(),
            PAIRED.replace("claimed", " "),
        ] {
            assert!(parse_claim_reply(body.as_bytes()).is_err(), "{body}");
        }
    }

    #[test]
    fn a_refusal_names_the_status_and_nothing_else() {
        let CoreError::Rejected {
            status, message, ..
        } = refused(410)
        else {
            panic!("expected a rejection");
        };

        assert_eq!(status, 410);
        assert_eq!(message, "The server refused pairing (HTTP 410).");
    }
}
