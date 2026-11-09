use markhor_contract::ids::TransferId;
use markhor_contract::transfer::{
    FolderPlan, PreviewTransfer, Refusal, RefusalReason, TargetAgent, TransferPreview,
};
use markhor_contract::transfer_steps::{SourceFacts, TargetFacts, TargetQuery};

use crate::handoff::key::AgentKey;
use crate::server_app::App;
use crate::transfer::machines::endpoint_of;
use crate::transfer::step_error::StepError;

/* hub words refusals; machines only name the reason */
fn message(refusal: &Refusal, agent: &str, target: &str) -> String {
    match refusal.reason {
        RefusalReason::AgentOff => format!("{agent} is not enabled on {target}"),
        RefusalReason::AgentSignedOut => format!("{agent} is signed out on {target}"),
        RefusalReason::AccountMissing => format!("That account is not on {target}"),
        RefusalReason::AgentTooOld => format!("{agent} is too old on {target}. Update it there"),
        RefusalReason::AgentMissing => format!("{agent} is not installed on {target}"),
        RefusalReason::ProjectMissing => format!("Add this repo on {target} first"),
        RefusalReason::BranchNotOnRemote => {
            "The branch is not on the remote. Push first".to_owned()
        }
        RefusalReason::BranchNotPushed => {
            "The branch has commits that are not pushed. Push first".to_owned()
        }
        RefusalReason::RemoteUnreachable => format!("{target} cannot reach the repo's remote"),
        _ => refusal.message.clone(),
    }
}

fn worded(facts: &SourceFacts, target: &TargetFacts, target_name: &str) -> Vec<Refusal> {
    let agent = AgentKey {
        harness: facts.harness,
        acp_agent: facts.acp_agent.clone(),
        account: None,
    }
    .label();

    facts
        .refusals
        .iter()
        .cloned()
        .chain(target.refusals.iter().map(|refusal| Refusal {
            reason: refusal.reason,
            message: message(refusal, &agent, target_name),
        }))
        .collect()
}

pub fn refusal_text(facts: &SourceFacts, target: &TargetFacts, target_name: &str) -> Vec<String> {
    worded(facts, target, target_name)
        .into_iter()
        .map(|refusal| refusal.message)
        .collect()
}

fn folder_plan(facts: &SourceFacts, target: &TargetFacts) -> FolderPlan {
    match (&facts.folder, &target.project) {
        (None, _) => FolderPlan::None,
        (Some(folder), Some(project)) => FolderPlan::Matched {
            project_name: project.name.clone(),
            branch: folder.branch.clone(),
            uncommitted_files: folder.uncommitted_files,
            patch_bytes: folder.patch_bytes,
        },
        (Some(folder), None) => FolderPlan::Missing {
            remote_url: folder.remote_url.clone(),
        },
    }
}

/* both machines answer; nothing locked, copied or changed */
pub async fn preview(app: &App, request: PreviewTransfer) -> Result<TransferPreview, StepError> {
    let source = endpoint_of(app, &request.source)?;
    let target = endpoint_of(app, &request.target)?;
    let facts = source
        .source_plan(TransferId::new_v7(), request.conversation_id)
        .await?;
    let query = TargetQuery {
        harness: facts.harness,
        acp_agent: facts.acp_agent.clone(),
        account: request.target_account,
        folder: facts.folder.clone(),
    };
    let answer = target.target_plan(&query).await?;
    let mut refusals = worded(&facts, &answer, target.name());

    if request.source == request.target {
        refusals.insert(
            0,
            Refusal {
                reason: RefusalReason::SameMachine,
                message: "The chat is already on that machine".to_owned(),
            },
        );
    }

    Ok(TransferPreview {
        environment_id: app.environment_id(),
        conversation_id: request.conversation_id,
        title: facts.title.clone(),
        source_name: source.name().to_owned(),
        target_name: target.name().to_owned(),
        harness: facts.harness,
        model: facts.settings.model.clone(),
        permission_mode: facts.settings.permission_mode,
        moves: facts.moves.clone(),
        folder: folder_plan(&facts, &answer),
        target_agent: TargetAgent {
            enabled: answer.enabled,
            status: answer.status,
        },
        target_accounts: answer.accounts,
        refusals,
    })
}
