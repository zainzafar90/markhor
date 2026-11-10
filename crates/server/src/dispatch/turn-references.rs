use markhor_contract::adapter::TurnImage;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::project::ReferenceDir;
use rusqlite::{Connection, params};

use crate::attachment::claim::{FileDelivery, turn_files, with_files};
use crate::attachment::files::AttachmentDir;
use crate::command::receipt::parse_harness;
use crate::op_error::OpError;
use crate::project::chat::chat_references;
use crate::queue::claim::Claim;
use crate::store::handle::Store;

pub type TurnInput = (String, Vec<ReferenceDir>, Vec<TurnImage>);

/* hint lines on a new chat's first turn */
pub async fn turn_input(
    store: &Store,
    dir: &AttachmentDir,
    claim: &Claim,
) -> Result<TurnInput, OpError> {
    let conversation_id = claim.conversation_id;
    let command_id = claim.command_id;
    let dir = dir.clone();
    let (saved, files) = store
        .read(move |conn| {
            let saved = chat_references(conn, conversation_id)?;

            let delivery = file_delivery(conn, conversation_id)?;

            Ok((saved, turn_files(conn, &dir, command_id, delivery)?))
        })
        .await?;
    let (references, gone): (Vec<_>, Vec<_>) = saved
        .into_iter()
        .partition(|reference| std::path::Path::new(&reference.path).is_dir());

    /* adapters refuse missing paths; skip, don't fail */
    for reference in gone {
        tracing::warn!(%conversation_id, path = %reference.path, "reference folder is gone; skipped");
    }
    let text = with_files(claim.text.clone(), &files);
    let text = if claim.resume {
        text
    } else {
        with_reference_lines(&references, text)
    };

    Ok((text, references, files.images))
}

/* Markhor gives ACP agents no file access */
fn file_delivery(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<FileDelivery, OpError> {
    let harness: String = conn.query_row(
        "SELECT harness FROM conversations WHERE conversation_id = ?1",
        params![conversation_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(match parse_harness(&harness)? {
        Harness::Acp => FileDelivery::InlineText,
        _ => FileDelivery::ByPath,
    })
}

pub fn with_reference_lines(references: &[ReferenceDir], text: String) -> String {
    if references.is_empty() {
        return text;
    }

    let mut lines: Vec<String> = references
        .iter()
        .map(|reference| match &reference.hint {
            Some(hint) => format!("Reference (read-only): {} — {hint}", reference.path),
            None => format!("Reference (read-only): {}", reference.path),
        })
        .collect();

    if text.trim_start().starts_with('/') {
        return format!("{text}\n\n{}", lines.join("\n"));
    }

    /* agent-only prefix; stored user text unchanged */
    lines.push(String::new());
    lines.push(text);

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use markhor_contract::project::ReferenceDir;

    use super::with_reference_lines;

    #[test]
    fn a_native_skill_stays_at_the_start_of_the_first_turn() {
        let references = vec![ReferenceDir {
            path: "/reference".into(),
            hint: None,
        }];
        let text = with_reference_lines(&references, "/skill review this".into());

        assert!(text.starts_with("/skill review this\n"));
        assert!(text.contains("Reference (read-only): /reference"));
    }

    #[test]
    fn reference_lines_lead_the_first_turn() {
        let references = vec![
            ReferenceDir {
                path: "/home/zain/samples/cards".to_owned(),
                hint: Some("card patterns are in src/components/cards".to_owned()),
            },
            ReferenceDir {
                path: "/home/zain/samples/landing".to_owned(),
                hint: None,
            },
        ];
        let expected = [
            "Reference (read-only): /home/zain/samples/cards — card patterns are in src/components/cards",
            "Reference (read-only): /home/zain/samples/landing",
            "",
            "build it",
        ]
        .join("\n");

        assert_eq!(
            with_reference_lines(&references, "build it".to_owned()),
            expected
        );
        assert_eq!(with_reference_lines(&[], "plain".to_owned()), "plain");
    }
}
