use markhor_adapter_fake::Point;
use markhor_contract::ids::ProjectId;
use markhor_contract::session_import::{ImportSession, SessionImportedReply};
use markhor_contract::session_store::is_uuid;

use crate::import::accounts::{account_folders, account_stores, read_any};
use crate::import::owner::refuse_while_unresolved;
use crate::import::source::{project_folders, session_adapter, with_sessions};
use crate::import::write::{earlier_import, write_import};
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::server_app::App;

/* read the files, then one transaction */
pub async fn import_session(
    app: &App,
    project_id: ProjectId,
    mut body: ImportSession,
) -> Result<SessionImportedReply, OpError> {
    if !is_uuid(&body.native_session_id.0) {
        return Err(OpError::invalid("session ids are UUIDs"));
    }

    /* one identity per session, whatever the casing */
    body.native_session_id.0.make_ascii_lowercase();

    let meta = app.store.meta();
    let lookup = body.clone();
    let (project, earlier) = app
        .store
        .read(move |conn| {
            let project = live_project(conn, project_id)?;

            Ok((project, earlier_import(conn, meta, &lookup)?))
        })
        .await?;

    if let Some(reply) = earlier {
        return Ok(reply);
    }

    let adapter = session_adapter(&app.submit.adapters, body.harness)?;
    let folders = project_folders(&project.path);
    let id = body.native_session_id.clone();
    let harness = body.harness;
    let accounts = account_folders(app, harness).await?;
    let tail = with_sessions(adapter, move |store| {
        read_any(store, &account_stores(harness, &accounts), &id, &folders)
    })
    .await?;

    app.barriers.reach(Point::AfterSessionRead).await;

    let reply = app
        .store
        .write(move |tx| {
            if let Some(reply) = earlier_import(tx, meta, &body)? {
                return Ok(reply);
            }

            refuse_while_unresolved(tx, body.harness)?;
            write_import(tx, meta, project_id, &body, tail)?;

            Ok(SessionImportedReply {
                environment_id: meta.environment_id,
                conversation_id: body.conversation_id,
                already_imported: false,
                replayed: false,
            })
        })
        .await?;

    tracing::info!(
        conversation = %reply.conversation_id,
        already = reply.already_imported,
        "agent session imported"
    );

    Ok(reply)
}
