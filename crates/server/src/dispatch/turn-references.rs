use zenro_contract::project::ReferenceDir;

use crate::op_error::OpError;
use crate::project::chat::chat_references;
use crate::queue::claim::Claim;
use crate::store::handle::Store;

/* a new chat's first turn gets the hint lines */
pub async fn turn_input(
    store: &Store,
    claim: &Claim,
) -> Result<(String, Vec<ReferenceDir>), OpError> {
    let conversation_id = claim.conversation_id;
    let saved = store
        .read(move |conn| chat_references(conn, conversation_id))
        .await?;
    let (references, gone): (Vec<_>, Vec<_>) = saved
        .into_iter()
        .partition(|reference| std::path::Path::new(&reference.path).is_dir());

    /* adapters refuse missing paths; skip, don't fail */
    for reference in gone {
        tracing::warn!(%conversation_id, path = %reference.path, "reference folder is gone; skipped");
    }
    let text = if claim.resume {
        claim.text.clone()
    } else {
        with_reference_lines(&references, claim.text.clone())
    };

    Ok((text, references))
}

/* agent-only prefix; the stored user block keeps the text */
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
