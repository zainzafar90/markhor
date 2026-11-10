use markhor_contract::turn_input::TurnImage;

use crate::attachment::claim::FileDelivery;
use crate::attachment::document::{document_kind, read_document};
use crate::attachment::text::{
    MAX_INLINE_BYTES, inline_note, is_text_like, read_text, refused_note,
};

pub fn file_note(file: &TurnImage, delivery: FileDelivery, budget: &mut usize) -> String {
    let by_path = || {
        format!(
            "[Attached file \"{}\" is saved at: {}]",
            file.name,
            file.path.display()
        )
    };

    if delivery == FileDelivery::ByPath {
        return by_path();
    }

    let limit = MAX_INLINE_BYTES.min(*budget);
    let read = if is_text_like(&file.name, &file.mime) {
        read_text(&file.path, limit)
    } else if let Some(kind) = document_kind(&file.name) {
        read_document(&file.path, kind, limit)
    } else {
        return by_path();
    };

    match read {
        Ok(text) => {
            *budget -= text.len();

            inline_note(&file.name, &text)
        }
        Err(error) => {
            tracing::warn!(name = %file.name, %error, "attached text not inlined");

            refused_note(&file.name, &file.path, &error)
        }
    }
}
