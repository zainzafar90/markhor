use markhor_contract::event::EventEnvelope;
use markhor_contract::file_image::FileImage;
use markhor_contract::file_write::{
    FileCreateRequest, FileEditsReply, FileEditsSettings, FileRenameReply, FileRenameRequest,
    FileWriteReply, FileWriteRequest,
};
use markhor_contract::folder_files::{FileText, FolderFiles};
use markhor_contract::media_link::MediaLink;
use markhor_contract::page_link::{PageLink, PageOpenRequest, PageRenewReply};

use super::{FixtureCheck, assert_round_trip};

pub const FILE_TYPED: &[FixtureCheck] = &[
    ("file-text", assert_round_trip::<FileText>),
    ("file-text-editable", assert_round_trip::<FileText>),
    ("file-text-last-writer", assert_round_trip::<FileText>),
    (
        "file-text-crlf-bom-reference",
        assert_round_trip::<FileText>,
    ),
    ("folder-files", assert_round_trip::<FolderFiles>),
    ("folder-files-reference", assert_round_trip::<FolderFiles>),
    ("folder-files-changed", assert_round_trip::<FolderFiles>),
    ("folder-files-links", assert_round_trip::<FolderFiles>),
    ("reply-file-image", assert_round_trip::<FileImage>),
    ("reply-media-link", assert_round_trip::<MediaLink>),
    ("page-open-request", assert_round_trip::<PageOpenRequest>),
    ("reply-page-open", assert_round_trip::<PageLink>),
    ("reply-page-renew", assert_round_trip::<PageRenewReply>),
    ("file-write-request", assert_round_trip::<FileWriteRequest>),
    (
        "file-write-request-overwrite",
        assert_round_trip::<FileWriteRequest>,
    ),
    ("reply-file-write", assert_round_trip::<FileWriteReply>),
    (
        "file-create-request",
        assert_round_trip::<FileCreateRequest>,
    ),
    (
        "file-rename-request",
        assert_round_trip::<FileRenameRequest>,
    ),
    ("reply-file-rename", assert_round_trip::<FileRenameReply>),
    (
        "file-edits-settings",
        assert_round_trip::<FileEditsSettings>,
    ),
    ("reply-file-edits", assert_round_trip::<FileEditsReply>),
    ("event-file-saved", assert_round_trip::<EventEnvelope>),
];
