use zenro_contract::event::EventEnvelope;
use zenro_contract::file_image::FileImage;
use zenro_contract::file_write::{FileWriteReply, FileWriteRequest};
use zenro_contract::folder_files::{FileText, FolderFiles};

use super::{FixtureCheck, assert_round_trip};

pub const FILE_TYPED: &[FixtureCheck] = &[
    ("file-text", assert_round_trip::<FileText>),
    ("file-text-editable", assert_round_trip::<FileText>),
    (
        "file-text-crlf-bom-reference",
        assert_round_trip::<FileText>,
    ),
    ("folder-files", assert_round_trip::<FolderFiles>),
    ("folder-files-reference", assert_round_trip::<FolderFiles>),
    ("reply-file-image", assert_round_trip::<FileImage>),
    ("file-write-request", assert_round_trip::<FileWriteRequest>),
    (
        "file-write-request-overwrite",
        assert_round_trip::<FileWriteRequest>,
    ),
    ("reply-file-write", assert_round_trip::<FileWriteReply>),
    (
        "pending-event-file-saved",
        assert_round_trip::<EventEnvelope>,
    ),
];
