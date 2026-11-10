use jiff::Timestamp;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::schedule_plan::{Schedule, ScheduleTarget};
use markhor_contract::schedule_task::{
    CreateScheduleTask, DEFAULT_LIMIT_GUARD_PERCENT, ResumeAtReset, ScheduleCreator,
    ScheduleTaskView,
};
use rusqlite::Connection;

use crate::adapter_select::Adapters;
use crate::op_error::OpError;
use crate::schedule::input::MAX_CATCH_UP_MINUTES;
use crate::schedule::ops::create_in;
use crate::schedule::resume::{ended_on_limit, offer_for};
use crate::schedule::task_row::{open_resume, task_view};

const RESUME_PROMPT: &str = "Continue where you left off.";
const MAX_TITLE_CHARS: usize = 70;

fn resume_title(conn: &Connection, chat: ConversationId) -> Result<String, OpError> {
    let title: String = conn.query_row(
        "SELECT title FROM conversations WHERE conversation_id = ?1",
        [chat.to_string()],
        |row| row.get(0),
    )?;
    let clipped: String = title.chars().take(MAX_TITLE_CHARS).collect();

    Ok(format!("Resume: {clipped}"))
}

/* the button and auto-resume share this */
pub fn resume_in(
    tx: &Connection,
    adapters: &Adapters,
    chat: ConversationId,
    body: &ResumeAtReset,
    now: i64,
) -> Result<(ScheduleTaskView, bool), OpError> {
    let offer = offer_for(tx, chat, now)?;
    let turn = ended_on_limit(tx, chat)?;
    let (Some(offer), Some(turn)) = (offer, turn) else {
        return Err(stale());
    };

    if offer.run_id != body.run_id {
        return Err(stale());
    }

    if let Some(existing) = open_resume(tx, chat.to_string(), turn.seq)? {
        return Ok((task_view(tx, &existing)?, true));
    }

    let reset: Timestamp = offer
        .resets_at
        .parse()
        .map_err(|_| OpError::Persistence("offer time is unreadable".to_owned()))?;
    let minute = Timestamp::from_second(reset.as_second().div_euclid(60) * 60 + 60)
        .map_err(|_| OpError::invalid("that time is out of range"))?;
    let request = CreateScheduleTask {
        task_id: body.task_id,
        name: resume_title(tx, chat)?,
        prompt: RESUME_PROMPT.to_owned(),
        schedule: Schedule::Once {
            at: minute.strftime("%Y-%m-%dT%H:%M").to_string(),
        },
        time_zone: "UTC".to_owned(),
        target: ScheduleTarget::Chat {
            conversation_id: chat,
        },
        enabled: true,
        /* a sleeping server still resumes once */
        catch_up_minutes: MAX_CATCH_UP_MINUTES,
        limit_guard_percent: DEFAULT_LIMIT_GUARD_PERCENT,
    };

    create_in(
        tx,
        adapters,
        &request,
        ScheduleCreator::Person,
        now,
        Some(turn.seq),
    )
}

fn stale() -> OpError {
    OpError::rejected(
        ErrorCode::RunMismatch,
        "that turn is no longer the chat's last, or its limit has no reset time",
    )
}
