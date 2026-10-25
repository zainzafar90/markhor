use std::time::Duration;

use reqwest::Client;
use serde::Serialize;
use serde_json::Value;

const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Probe {
    Zenro,
    OtherService,
    Unreachable,
}

/* no token: Zenro answers 401 with its body */
pub async fn probe(client: &Client, origin: &str) -> Probe {
    let response = client
        .get(format!("{origin}/v1/environment"))
        .timeout(PROBE_TIMEOUT)
        .send()
        .await;

    let response = match response {
        Ok(response) => response,
        Err(error) if error.is_connect() || error.is_timeout() => return Probe::Unreachable,
        Err(error) => {
            log::warn!("probe {origin}: {error}");
            return Probe::OtherService;
        }
    };
    let status = response.status().as_u16();

    match response.text().await {
        Ok(body) => classify(status, &body),
        Err(error) => {
            log::warn!("probe {origin}: cannot read the body: {error}");
            Probe::OtherService
        }
    }
}

pub fn classify(status: u16, body: &str) -> Probe {
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return Probe::OtherService;
    };
    let has_env = value.get("environment_id").is_some();
    let zenro = match status {
        200 => has_env && value.get("journal_generation").is_some(),
        401 => has_env && value.get("error").and_then(Value::as_str) == Some("unauthorized"),
        _ => false,
    };

    if zenro {
        Probe::Zenro
    } else {
        Probe::OtherService
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_zenro_by_its_unauthorized_body() {
        let body = r#"{"environment_id":null,"error":"unauthorized","message":"x"}"#;

        assert_eq!(classify(401, body), Probe::Zenro);
    }

    #[test]
    fn anything_else_on_the_port_is_another_service() {
        assert_eq!(
            classify(401, r#"{"error":"unauthorized"}"#),
            Probe::OtherService
        );
        assert_eq!(classify(200, "<html>hello</html>"), Probe::OtherService);
        assert_eq!(
            classify(404, r#"{"environment_id":1}"#),
            Probe::OtherService
        );
    }
}
