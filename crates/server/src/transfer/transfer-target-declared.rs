use markhor_contract::transfer_inbox::BeginInbox;

use crate::transfer::files::FileName;

/* bytes the manifest promised for this file */
pub fn declared_size(begin: &BeginInbox, name: FileName) -> Option<u64> {
    match name {
        FileName::Patch => begin.locked.facts.folder.as_ref().map(|f| f.patch_bytes),
        FileName::Attachment(id) => begin
            .locked
            .attachments
            .iter()
            .find(|file| file.reference.attachment_id == id)
            .map(|file| file.reference.size),
    }
}

/* absent: an older sender sealed nothing */
pub fn declared_patch_hash(begin: &BeginInbox) -> Option<&str> {
    begin
        .locked
        .facts
        .folder
        .as_ref()
        .and_then(|folder| folder.patch_sha256.as_deref())
}
