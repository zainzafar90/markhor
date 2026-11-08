use markhor_contract::adapter::{SteerInput, TurnRequest};
use markhor_contract::ids::RunId;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::command_api::SlashCommand;
use crate::drive::PromptTask;
use crate::http::{HttpError, Reply, encode_directory};
use crate::prompt_id::prompt_message_id;
use crate::session_api::{SessionApi, success_json};
use crate::steer_inbox::Steering;

/* compaction never takes steers */
pub fn first_input(
    api: &SessionApi,
    request: &TurnRequest,
    files: Vec<Value>,
    command: Option<SlashCommand>,
    steers: mpsc::Receiver<SteerInput>,
) -> (PromptTask, Steering) {
    if request.compacts() {
        return (tokio::spawn(api.clone().compact()), Steering::new(None));
    }

    if let Some(command) = command {
        let task = tokio::spawn(api.clone().command(command));

        return (task, Steering::new(Some(steers)));
    }

    let prompt = api
        .clone()
        .prompt(request.text.clone(), request.run_id, files);

    (tokio::spawn(prompt), Steering::new(Some(steers)))
}

impl SessionApi {
    /* queue, never the server's default steer */
    pub async fn prompt(
        self,
        text: String,
        run_id: RunId,
        files: Vec<Value>,
    ) -> Result<Reply, HttpError> {
        let id = prompt_message_id(run_id);
        let mut body = json!({ "id": id, "text": text, "delivery": "queue" });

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
