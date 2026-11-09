use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};
use tokio::process::Command;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::launch::resolve_binary;

const PROBE_LIMIT: Duration = Duration::from_secs(10);

/* table of provider, model, sizes; signed-in providers only */
pub fn parse_models(text: &str) -> Vec<ModelInfo> {
    let mut models = vec![ModelInfo {
        id: "default".to_owned(),
        label: "Default".to_owned(),
        is_default: true,
        efforts: None,
        context_window: None,
        accepts_images: None,
    }];

    let mut lines = text.lines();
    let images = lines.next().and_then(images_column);

    models.extend(lines.filter_map(|line| parse_line(line, images)));
    models
}

/* where the header puts its images column */
fn images_column(header: &str) -> Option<usize> {
    header.split_whitespace().position(|name| name == "images")
}

/* yes or no; anything else is not said */
fn accepts_images(columns: &[&str], at: Option<usize>) -> Option<bool> {
    match columns.get(at?).copied()? {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

fn parse_line(line: &str, images: Option<usize>) -> Option<ModelInfo> {
    let columns: Vec<&str> = line.split_whitespace().collect();
    let (provider, model) = (*columns.first()?, *columns.get(1)?);
    let id = format!("{provider}/{model}");

    valid_id(&id).then(|| ModelInfo {
        id,
        label: format!("{model} ({provider})"),
        is_default: false,
        efforts: None,
        context_window: None,
        accepts_images: accepts_images(&columns, images),
    })
}

/* an id goes into argv after --model */
fn valid_id(id: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-_.:/".contains(c);

    !id.starts_with('-') && id.chars().all(allowed)
}

async fn ask(binary: &Path, cwd: &Path) -> Result<ProbedModels, ProbeError> {
    let run = Command::new(binary)
        .arg("--list-models")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = timeout(PROBE_LIMIT, run)
        .await
        .map_err(|_| ProbeError::Failed("pi did not list its models in time".to_owned()))?
        .map_err(|error| ProbeError::Unavailable(error.to_string()))?;

    if !output.status.success() {
        return Err(ProbeError::Failed(
            "pi could not list its models".to_owned(),
        ));
    }

    Ok(ProbedModels {
        source: ModelSource::Agent,
        models: parse_models(&String::from_utf8_lossy(&output.stdout)),
    })
}

pub fn probe_models(configured: &Path, cwd: &Path) -> ProbeReply<ProbedModels> {
    let binary = match resolve_binary(configured, std::env::var_os("PATH")) {
        Ok(binary) => binary,
        Err(error) => return probe_answer(Err(ProbeError::Unavailable(error.to_string()))),
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let cwd = cwd.to_path_buf();

    runtime.spawn(async move {
        if reply.send(ask(&binary, &cwd).await).is_err() {
            tracing::debug!("pi model list answered after its caller left");
        }
    });

    receiver
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "provider    model      context  max-out  thinking  images
moonshotai  kimi-k3    1.0M     1.0M     yes       yes
radius      balanced   1.0M     131.1K   yes       yes
";

    #[test]
    fn the_table_becomes_default_then_each_model() {
        let models = parse_models(TABLE);
        let ids: Vec<&str> = models.iter().map(|model| model.id.as_str()).collect();

        assert_eq!(ids, ["default", "moonshotai/kimi-k3", "radius/balanced"]);
        assert_eq!(models[1].label, "kimi-k3 (moonshotai)");
        assert!(models[0].is_default);
    }

    #[test]
    fn each_row_reports_its_own_images_column() {
        let table = "provider  model  context  images\na  one  1M  yes\nb  two  1M  no\nc  three  1M  ?\nd  four\n";
        let models = parse_models(table);
        let images: Vec<Option<bool>> = models.iter().map(|model| model.accepts_images).collect();

        assert_eq!(images, [None, Some(true), Some(false), None, None]);
    }

    #[test]
    fn a_table_without_an_images_column_says_nothing() {
        let models = parse_models("provider model\na one\n");

        assert_eq!(models[1].accepts_images, None);
    }

    #[test]
    fn an_unsafe_id_is_dropped() {
        let models = parse_models("provider model\n--flag x\nbad na$me y\n");

        assert_eq!(models.len(), 1);
    }
}
