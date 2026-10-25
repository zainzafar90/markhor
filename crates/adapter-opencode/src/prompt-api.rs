use serde_json::{Value, json};

use crate::api::{SessionApi, success_json};
use crate::http::{HttpError, Reply, encode_directory};

impl SessionApi {
    /* queue, never the server's default steer */
    pub async fn prompt(self, text: String, files: Vec<Value>) -> Result<Reply, HttpError> {
        let mut body = json!({ "text": text, "delivery": "queue" });

        if !files.is_empty() {
            body["files"] = Value::from(files);
        }

        self.call("POST", &self.path(&self.session, "/prompt"), Some(&body))
            .await
    }

    /* agent, model and variant live on the session */
    pub async fn steer(self, inbox: String, text: String) -> Result<Reply, HttpError> {
        let body = json!({ "id": inbox, "text": text, "delivery": "steer" });

        self.call("POST", &self.path(&self.session, "/prompt"), Some(&body))
            .await
    }

    pub async fn cancel_steer(&self, inbox: &str) -> Result<(), String> {
        let tail = format!("/inbox/{}", encode_directory(inbox));

        let reply = self
            .call("DELETE", &self.path(&self.session, &tail), None)
            .await
            .map_err(|error| error.to_string())?;

        success_json(&reply, "steer cancel").map(|_| ())
    }
}
