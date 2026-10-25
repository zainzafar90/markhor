use zenro_contract::adapter::TurnImage;
use zenro_contract::project::ReferenceDir;

use crate::attachment::claim::{turn_files, with_files};
use crate::attachment::files::AttachmentDir;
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

            Ok((saved, turn_files(conn, &dir, command_id)?))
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

/* agent-only prefix; stored user text unchanged */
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

    lines.push(String::new());
    lines.push(text);

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use zenro_contract::project::ReferenceDir;

    use super::with_reference_lines;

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
