use std::path::Path;

use markhor_contract::adapter::{ProbeReply, probe_answer};
use markhor_contract::model_list::ProbedModels;

use crate::available_models::native_available_models;
use crate::model_handshake::probe_handshake_models;
use crate::model_list::{claude_models, is_pinned, restrict};

/* static: Claude Code has no list call */
pub fn probe_claude_models(
    binary: &Path,
    cwd: &Path,
    config_root: Option<&Path>,
) -> ProbeReply<ProbedModels> {
    let env = |key: &str| std::env::var(key).ok().filter(|value| !value.is_empty());

    if is_pinned(env) {
        let allowed = native_available_models(cwd, config_root);

        return probe_answer(Ok(restrict(claude_models(env), &allowed)));
    }

    probe_handshake_models(binary, cwd, config_root)
}
