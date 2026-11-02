use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_adapter_opencode::{OpenCodeAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, ProbeError};
use markhor_contract::model_list::ModelSource;
use tempfile::TempDir;

use crate::fake_opencode::{fast_timeouts, fixtures, process_gone};

const LONG_ID: &str = "opencode/model-with-a-long-name-for-the-output-cap";

struct Rig {
    root: TempDir,
}

fn rig(out: &str, mode: &str) -> Rig {
    let root = TempDir::new().unwrap();

    std::fs::write(root.path().join("models-out"), out).unwrap();
    std::fs::write(root.path().join("models-mode"), mode).unwrap();

    Rig { root }
}

impl Rig {
    fn adapter(&self, request: Duration) -> OpenCodeAdapter {
        let binary = fixtures().join("fake-opencode-models.sh");

        OpenCodeAdapter::new(
            Some(binary),
            Timeouts {
                request,
                ..fast_timeouts()
            },
        )
    }

    fn file(&self, name: &str) -> String {
        std::fs::read_to_string(self.root.path().join(name)).unwrap()
    }

    fn path(&self) -> &Path {
        self.root.path()
    }
}

#[tokio::test]
async fn an_idle_server_lists_models_from_the_cli_in_the_server_shape() {
    let rig = rig(
        "opencode-go/claude-haiku-5-5\n\nnot a model\nopenrouter/anthropic/claude-5\nbare\n",
        "",
    );
    let probed = rig
        .adapter(Duration::from_secs(5))
        .probe_models(rig.path())
        .await
        .unwrap()
        .unwrap();
    let ids: Vec<_> = probed
        .models
        .iter()
        .map(|m| (m.id.as_str(), m.label.as_str()))
        .collect();

    assert_eq!(probed.source, ModelSource::Agent);
    assert_eq!(
        ids,
        [
            (
                "opencode-go/claude-haiku-5-5",
                "opencode-go/claude-haiku-5-5"
            ),
            (
                "openrouter/anthropic/claude-5",
                "openrouter/anthropic/claude-5"
            ),
        ]
    );
    assert!(
        probed
            .models
            .iter()
            .all(|m| !m.is_default && m.efforts.is_none())
    );
    assert_eq!(rig.file("models-args"), "models\n--standalone\n");
}

#[tokio::test]
async fn a_failing_cli_is_a_failed_probe_not_an_empty_list() {
    let rig = rig("", "fail");
    let answer = rig
        .adapter(Duration::from_secs(5))
        .probe_models(rig.path())
        .await
        .unwrap();

    assert!(
        matches!(&answer, Err(ProbeError::Failed(why)) if why.contains("exit 3")),
        "{answer:?}"
    );
}

#[tokio::test]
async fn a_cli_with_no_models_is_a_failed_probe() {
    let rig = rig("\n  \njunk line\n", "");
    let answer = rig
        .adapter(Duration::from_secs(5))
        .probe_models(rig.path())
        .await
        .unwrap();

    assert!(matches!(answer, Err(ProbeError::Failed(_))), "{answer:?}");
}

#[tokio::test]
async fn a_hung_cli_times_out_and_is_killed() {
    let rig = rig("", "hang");
    tokio::time::pause();

    let probe = rig
        .adapter(Duration::from_millis(500))
        .probe_models(rig.path());
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let pid: i32 = loop {
        if let Some(pid) = std::fs::read_to_string(rig.path().join("models-pid"))
            .ok()
            .and_then(|text| text.trim().parse().ok())
        {
            break pid;
        }

        assert!(
            std::time::Instant::now() < deadline,
            "the CLI never started"
        );
        tokio::task::yield_now().await;
    };

    tokio::time::advance(Duration::from_millis(500)).await;
    tokio::time::resume();

    let answer = probe.await.unwrap();

    assert!(
        matches!(&answer, Err(ProbeError::Failed(why)) if why.contains("timed out")),
        "{answer:?}"
    );
    assert!(process_gone(pid).await);
}

#[tokio::test]
async fn endless_output_is_capped_without_a_cut_off_model() {
    let rig = rig("", "huge");
    let probed = rig
        .adapter(Duration::from_secs(5))
        .probe_models(rig.path())
        .await
        .unwrap()
        .unwrap();

    assert!(probed.models.len() > 100);
    assert!(probed.models.iter().all(|m| m.id == LONG_ID));
}

#[tokio::test]
async fn a_missing_binary_is_an_unavailable_probe() {
    let adapter = OpenCodeAdapter::new(
        Some(PathBuf::from("/nonexistent/opencode")),
        fast_timeouts(),
    );
    let answer = adapter.probe_models(Path::new("/tmp")).await.unwrap();

    assert!(
        matches!(answer, Err(ProbeError::Unavailable(_))),
        "{answer:?}"
    );
}

#[tokio::test]
async fn a_failed_list_is_tried_once_more() {
    let rig = rig("opencode-go/claude-haiku-5-5\n", "fail-once");
    let probed = rig
        .adapter(Duration::from_secs(5))
        .probe_models(rig.path())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(probed.models.len(), 1);
    assert_eq!(rig.file("models-runs").lines().count(), 2);
}

#[tokio::test]
async fn a_timeout_is_not_tried_again() {
    let rig = rig("", "hang");
    let answer = rig
        .adapter(Duration::from_millis(400))
        .probe_models(rig.path())
        .await
        .unwrap();

    assert!(answer.is_err());
    assert_eq!(rig.file("models-runs").lines().count(), 1);
}
