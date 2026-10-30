use std::time::Duration;

use markhor_contract::device::{PairClaim, PairedDevice};
use reqwest::{Client, Response, redirect::Policy};

use crate::mobile::link::PairTarget;
use crate::mobile::state::Pairing;

async fn checked_response(response: Result<Response, reqwest::Error>) -> Result<Response, String> {
    let response = response.map_err(|_| {
        "No reply from the pairing server. The pairing outcome may be unknown.".to_owned()
    })?;

    if !response.status().is_success() {
        return Err(format!(
            "The server refused pairing (HTTP {}).",
            response.status().as_u16()
        ));
    }

    Ok(response)
}

pub async fn claim(target: PairTarget) -> Result<Pairing, String> {
    if !target.carries_credential {
        return Err("Paste a pairing link containing #pair= or #token=.".to_owned());
    }

    let fragment =
        url::form_urlencoded::parse(target.url.fragment().unwrap_or_default().as_bytes());
    let parameters: Vec<_> = fragment.collect();
    let code = parameters
        .iter()
        .find(|(key, _)| key == "pair")
        .map(|(_, value)| value.trim().to_owned());
    let supplied = parameters
        .iter()
        .find(|(key, _)| key == "token")
        .map(|(_, value)| value.trim().to_owned());
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| "Cannot initialize pairing.".to_owned())?;

    let token = match code.filter(|code| !code.is_empty()) {
        Some(code) => {
            let response = checked_response(
                client
                    .post(format!("{}/v1/pair", target.origin))
                    .json(&PairClaim { code })
                    .send()
                    .await,
            )
            .await?;

            read_claim_response(response).await?
        }
        None => {
            let token = supplied
                .filter(|token| !token.is_empty())
                .ok_or("Paste a pairing link containing #pair= or #token=.")?;

            checked_response(
                client
                    .get(format!("{}/v1/environment", target.origin))
                    .bearer_auth(&token)
                    .send()
                    .await,
            )
            .await?;
            token
        }
    };

    if token.trim().is_empty() {
        return Err("The server returned an empty pairing token.".to_owned());
    }

    Ok(Pairing {
        origin: target.origin,
        token: Some(token),
    })
}

async fn read_claim_response(mut response: Response) -> Result<String, String> {
    let mut bytes = Vec::new();

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Incomplete pairing reply.".to_owned())?
    {
        if bytes.len() + chunk.len() > 65_536 {
            return Err("Pairing reply is too large.".to_owned());
        }

        bytes.extend_from_slice(&chunk);
    }

    let paired: PairedDevice =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid pairing reply.".to_owned())?;

    if paired.token.trim().is_empty() {
        return Err("The server returned an empty pairing token.".to_owned());
    }

    Ok(paired.token)
}

#[cfg(test)]
#[path = "pair-claim-tests.rs"]
mod tests;
