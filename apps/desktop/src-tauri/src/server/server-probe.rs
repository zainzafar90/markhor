use std::time::Duration;

use markhor_contract::reply::{EnvironmentInfo, ErrorCode, ErrorReply};
use reqwest::Client;
use serde::Serialize;

const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Probe {
    Markhor,
    OtherService,
    Unreachable,
}

/* no token: Markhor answers 401 with its body */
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
    let markhor = match status {
        200 => serde_json::from_str::<EnvironmentInfo>(body).is_ok(),
        401 => serde_json::from_str::<ErrorReply>(body)
            .is_ok_and(|reply| reply.error == ErrorCode::Unauthorized),
        _ => false,
    };

    if markhor {
        Probe::Markhor
    } else {
        Probe::OtherService
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_markhor_by_its_unauthorized_body() {
        let body = r#"{"environment_id":null,"error":"unauthorized","message":"x"}"#;

        assert_eq!(classify(401, body), Probe::Markhor);
    }

    #[test]
    fn knows_markhor_by_its_environment() {
        let body = r#"{"environment_id":"01a172d9-dc64-743a-a601-c37457ba2e8d","journal_generation":1,"seq":0,"harnesses":["claude"]}"#;

        assert_eq!(classify(200, body), Probe::Markhor);
        assert_eq!(
            classify(200, r#"{"environment_id":1}"#),
            Probe::OtherService
        );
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
