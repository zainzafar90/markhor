use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use markhor_adapter_acp::{
    AcpAgentSpec, AuthState, GOOGLE_METHOD, SignInError, SignInLink, Timeouts, check_auth, sign_in,
    terminal_login,
};
use markhor_contract::acp_agent::AcpAgentId;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::watch;

use crate::fake_acp::fast;

struct Agy {
    root: TempDir,
    spec: AcpAgentSpec,
    links: Arc<Mutex<Vec<SignInLink>>>,
}

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-antigravity-acp.py")
}

impl Agy {
    fn new(mut scenario: Value) -> Self {
        let root = TempDir::new().unwrap();
        let marker = root.path().join("signed-in");

        scenario["marker"] = json!(marker);
        scenario["log"] = json!(root.path().join("received.jsonl"));
        scenario["env_log"] = json!(root.path().join("env.json"));

        let path = root.path().join("scenario.json");

        std::fs::write(&path, scenario.to_string()).unwrap();
        std::fs::create_dir(root.path().join("empty")).unwrap();

        let spec = AcpAgentSpec {
            id: AcpAgentId::parse("antigravity").unwrap(),
            label: "Antigravity".to_owned(),
            command: script(),
            args: vec![path.display().to_string()],
            env_allow: Vec::new(),
        };

        Self {
            root,
            spec,
            links: Arc::default(),
        }
    }

    fn cwd(&self) -> PathBuf {
        self.root.path().join("empty")
    }

    fn signed_in(&self) -> bool {
        self.root.path().join("signed-in").exists()
    }

    fn methods(&self) -> Vec<Value> {
        std::fs::read_to_string(self.root.path().join("received.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    async fn sign_in(&self, wait: Duration) -> Result<(), SignInError> {
        let (_keep, cancel) = watch::channel(false);

        let links = Arc::clone(&self.links);

        sign_in(&self.spec, &self.cwd(), fast(), wait, cancel, move |link| {
            links.lock().unwrap().push(link);
        })
        .await
    }

    async fn check(&self) -> AuthState {
        check_auth(&self.spec, &self.cwd(), fast()).await.unwrap()
    }
}

#[tokio::test]
async fn a_signed_out_agent_reports_signed_out_and_a_signed_in_one_reports_ready() {
    let agy = Agy::new(json!({}));

    assert_eq!(agy.check().await, AuthState::SignedOut);

    std::fs::write(agy.root.path().join("signed-in"), "").unwrap();

    assert_eq!(agy.check().await, AuthState::SignedIn);
}

#[tokio::test]
async fn sign_in_authenticates_with_the_advertised_google_method_then_reads_signed_in() {
    let agy = Agy::new(json!({}));

    agy.sign_in(Duration::from_secs(10)).await.unwrap();

    let sent = agy.methods();
    let call = sent.iter().find(|m| m["method"] == "authenticate").unwrap();

    assert_eq!(call["params"]["methodId"], GOOGLE_METHOD);
    assert!(agy.signed_in());
    assert_eq!(agy.check().await, AuthState::SignedIn);
}

#[tokio::test]
async fn an_agent_without_a_google_method_is_not_authenticated() {
    let agy = Agy::new(json!({ "methods": [{ "id": "gemini-api-key", "name": "Key" }] }));

    assert_eq!(
        agy.sign_in(Duration::from_secs(10)).await,
        Err(SignInError::NoGoogleMethod)
    );
    assert!(!agy.methods().iter().any(|m| m["method"] == "authenticate"));
}

#[tokio::test]
async fn a_sign_in_the_user_never_finishes_times_out_and_stops_the_agent() {
    let agy = Agy::new(json!({ "authenticate_sleep": 30 }));
    let started = Instant::now();

    assert_eq!(
        agy.sign_in(Duration::from_millis(400)).await,
        Err(SignInError::TimedOut)
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(!agy.signed_in());
}

#[tokio::test]
async fn cancelling_a_sign_in_returns_at_once_and_signs_nobody_in() {
    let agy = Agy::new(json!({ "authenticate_sleep": 30 }));
    let (stop, cancel) = watch::channel(false);
    let started = Instant::now();
    let cwd = agy.cwd();
    let flow = sign_in(
        &agy.spec,
        &cwd,
        fast(),
        Duration::from_secs(60),
        cancel,
        |_| {},
    );
    let (outcome, ()) = tokio::join!(flow, async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        stop.send(true).unwrap();
    });

    assert_eq!(outcome, Err(SignInError::Cancelled));
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(!agy.signed_in());
}

#[tokio::test]
async fn an_authenticate_error_is_a_failure_with_the_agents_words() {
    let agy = Agy::new(json!({ "authenticate_error": "account blocked" }));
    let outcome = agy.sign_in(Duration::from_secs(10)).await;

    assert!(matches!(outcome, Err(SignInError::Failed(text)) if text.contains("account blocked")));
}

#[tokio::test]
async fn a_missing_binary_is_an_error_not_signed_out() {
    let mut agy = Agy::new(json!({}));

    agy.spec.command = agy.root.path().join("missing");

    assert!(
        check_auth(&agy.spec, &agy.cwd(), Timeouts::default())
            .await
            .is_err()
    );
}

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth?response_type=code\
&redirect_uri=http%3A%2F%2F127.0.0.1%3A51234%2F&state=abc";

#[tokio::test]
async fn the_link_the_agent_gives_its_browser_command_is_reported() {
    let agy = Agy::new(json!({ "auth_url": AUTH_URL, "authenticate_sleep": 1 }));

    agy.sign_in(Duration::from_secs(10)).await.unwrap();

    let links = agy.links.lock().unwrap();

    assert_eq!(links.len(), 1);
    assert_eq!(links[0].authorization_url, AUTH_URL);
    assert_eq!(links[0].redirect_uri, "http://127.0.0.1:51234/");
    assert_eq!(links[0].state, "abc");
}

#[tokio::test]
async fn the_link_line_the_agent_prints_on_stdout_is_reported() {
    let agy = Agy::new(json!({ "stdout_url": AUTH_URL, "authenticate_sleep": 1 }));

    agy.sign_in(Duration::from_secs(10)).await.unwrap();

    let links = agy.links.lock().unwrap();

    assert_eq!(links.first().map(|link| link.state.as_str()), Some("abc"));
    assert_eq!(links[0].authorization_url, AUTH_URL);
}

#[tokio::test]
async fn a_terminal_method_gives_the_args_and_env_to_run_and_signs_nobody_in() {
    let agy = Agy::new(json!({ "methods": [
        { "id": "key", "name": "Key" },
        { "id": "login", "name": "Login", "type": "terminal",
          "args": ["auth", "login"], "env": { "FORCE_TTY": "1" } },
    ] }));
    let login = terminal_login(&agy.spec, &agy.cwd(), fast(), None)
        .await
        .unwrap();

    assert_eq!(login.method_id, "login");
    assert_eq!(login.args, ["auth", "login"]);
    assert_eq!(login.env, [("FORCE_TTY".to_owned(), "1".to_owned())]);
    assert!(!agy.methods().iter().any(|m| m["method"] == "authenticate"));
    assert!(!agy.signed_in());
}

#[tokio::test]
async fn an_agent_with_no_terminal_method_gives_no_login() {
    let agy = Agy::new(json!({}));

    assert!(
        terminal_login(&agy.spec, &agy.cwd(), fast(), None)
            .await
            .is_err()
    );
}
