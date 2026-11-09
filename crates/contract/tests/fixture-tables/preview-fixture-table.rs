use markhor_contract::preview::{
    OpenPreview, PreviewLocation, PreviewServers, PreviewSlotReply, PreviewSlots, PreviewTicket,
    PreviewTicketRequest,
};

use super::{FixtureCheck, assert_round_trip};

pub const PREVIEW_TYPED: &[FixtureCheck] = &[
    ("preview-open", assert_round_trip::<OpenPreview>),
    ("reply-preview-servers", assert_round_trip::<PreviewServers>),
    ("reply-preview-slot", assert_round_trip::<PreviewSlotReply>),
    ("reply-preview-slots", assert_round_trip::<PreviewSlots>),
    (
        "preview-ticket-request",
        assert_round_trip::<PreviewTicketRequest>,
    ),
    ("reply-preview-ticket", assert_round_trip::<PreviewTicket>),
    (
        "reply-preview-location",
        assert_round_trip::<PreviewLocation>,
    ),
];
