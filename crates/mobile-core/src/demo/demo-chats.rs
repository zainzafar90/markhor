use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use markhor_contract::block::{AttentionKind, ConversationStatus, ConversationSummary};
use markhor_contract::conversation_marks::Snooze;
use markhor_contract::conversation_outcome::{LastRunOutcome, PendingAsk};
use markhor_contract::event::RunEndStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ApprovalId, ProjectId, QuestionId};

use crate::demo::demo_ids::{at, conversation, id};
use crate::ffi::ffi_error::CoreError;

struct Spec {
    n: u16,
    title: &'static str,
    harness: Harness,
    status: ConversationStatus,
    attention: Option<AttentionKind>,
    ago: i64,
    unread: bool,
    outcome: Option<LastRunOutcome>,
    ask: Option<PendingAsk>,
    snoozed: bool,
    tasks: Vec<(&'static str, BackgroundTaskKind)>,
}

impl Spec {
    fn new(
        n: u16,
        title: &'static str,
        harness: Harness,
        status: ConversationStatus,
        ago: i64,
    ) -> Self {
        Self {
            n,
            title,
            harness,
            status,
            attention: None,
            ago,
            unread: false,
            outcome: None,
            ask: None,
            snoozed: false,
            tasks: Vec::new(),
        }
    }
}

fn chat(
    base: &ConversationSummary,
    spec: Spec,
    now: i64,
) -> Result<ConversationSummary, CoreError> {
    let mut chat = base.clone();

    chat.conversation_id = conversation(spec.n)?;
    chat.title = spec.title.to_owned();
    chat.harness = spec.harness;
    chat.status = spec.status;
    chat.attention = spec.attention;
    chat.last_activity_at = at(now, spec.ago)?;
    chat.project_id = Some(ProjectId(id('1', 1 + spec.n % 2)?));
    chat.worktree_id = None;
    chat.output_seq = 20;
    chat.marks.seen_seq = if spec.unread { 18 } else { 20 };
    chat.marks.pinned = false;
    chat.marks.snooze = spec.snoozed.then_some(Snooze {
        after_seq: 20,
        until: None,
    });
    chat.last_run_outcome = spec.outcome;
    chat.pending_ask = spec.ask;
    chat.background_task_count = u32::try_from(spec.tasks.len()).unwrap_or(u32::MAX);
    chat.background_tasks = spec
        .tasks
        .into_iter()
        .zip(1..)
        .map(|((description, kind), n)| BackgroundTask {
            id: format!("demo-task-{n}"),
            kind,
            description: description.to_owned(),
        })
        .collect();

    Ok(chat)
}

fn outcome(status: RunEndStatus, reason: Option<&str>) -> Option<LastRunOutcome> {
    Some(LastRunOutcome {
        status,
        reason: reason.map(str::to_owned),
    })
}

fn approval_ask(n: u16) -> Result<Option<PendingAsk>, CoreError> {
    Ok(Some(PendingAsk::Approval {
        approval_id: ApprovalId(id('d', n)?),
        summary: "Run a command".to_owned(),
    }))
}

fn question_ask() -> Result<Option<PendingAsk>, CoreError> {
    Ok(Some(PendingAsk::Question {
        question_id: QuestionId(id('f', 1)?),
        summary: "Answer a question".to_owned(),
    }))
}

fn specs() -> Result<Vec<Spec>, CoreError> {
    use ConversationStatus::{Idle, NeedsAttention, Running};

    let approval = Some(AttentionKind::Approval);
    let mut chats = vec![
        Spec::new(1, "Dark mode toggle", Harness::Claude, NeedsAttention, 4),
        Spec::new(
            2,
            "Regenerate the lockfile",
            Harness::Codex,
            NeedsAttention,
            12,
        ),
        Spec::new(
            3,
            "Pick a test runner",
            Harness::Opencode,
            NeedsAttention,
            30,
        ),
        Spec::new(4, "Fix the flaky sync test", Harness::Claude, Running, 1),
        Spec::new(5, "Migrate the billing job", Harness::Codex, Idle, 120),
        Spec::new(6, "Tidy the README", Harness::Claude, Idle, 180),
        Spec::new(7, "Old spike on caching", Harness::Pi, Idle, 300),
    ];

    chats[0].attention = approval;
    chats[0].ask = approval_ask(1)?;
    chats[1].attention = approval;
    chats[1].ask = approval_ask(2)?;
    chats[2].attention = Some(AttentionKind::Question);
    chats[2].ask = question_ask()?;
    chats[4].unread = true;
    chats[4].outcome = outcome(
        RunEndStatus::Failed,
        Some("Agent error: the process exited with code 1"),
    );
    chats[5].unread = true;
    chats[5].outcome = outcome(RunEndStatus::Completed, None);
    chats[6].snoozed = true;
    chats[5].tasks = vec![
        ("pnpm dev --host", BackgroundTaskKind::Command),
        ("Review the settings migration", BackgroundTaskKind::Agent),
    ];

    Ok(chats)
}

pub fn demo_chats(
    base: &ConversationSummary,
    now: i64,
) -> Result<Vec<ConversationSummary>, CoreError> {
    specs()?
        .into_iter()
        .map(|spec| chat(base, spec, now))
        .collect()
}
