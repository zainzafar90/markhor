use markhor_contract::block::Block;

use crate::ffi::ffi_records_chat::RowBody;
use crate::show::show_output::{read_next_step, read_show_file};

/* None: unreadable output stays an ordinary tool row */
pub fn show_body(block: &Block) -> Option<RowBody> {
    if let Some(shown) = read_show_file(block) {
        return Some(RowBody::FileCard {
            files: shown.files,
            caption: shown.caption,
        });
    }

    read_next_step(block).map(|step| RowBody::NextStep {
        text: step.question.unwrap_or(step.recap),
    })
}
