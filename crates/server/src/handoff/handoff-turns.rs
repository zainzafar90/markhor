use markhor_contract::attachment::{AttachmentKind, AttachmentRef};
use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::CommandId;

use crate::handoff::brief::TurnText;
use crate::handoff::steps::merge_edits;
use crate::share::redact::redact_text;
use crate::share::select::is_visible;
use crate::share::tool_line::{ToolStep, tool_line};

/* tool-heavy turn stays a few lines */
const MAX_STEPS: usize = 12;

pub struct Scrub<'a> {
    pub cwd: &'a str,
    pub home: &'a str,
}

fn clean(text: &str, scrub: &Scrub<'_>) -> String {
    redact_text(text, scrub.home).text
}

fn image_notes(attachments: &[AttachmentRef], scrub: &Scrub<'_>) -> String {
    attachments
        .iter()
        .filter(|file| file.kind == AttachmentKind::Image)
        .map(|file| format!("\n(image not carried: {})", clean(&file.name, scrub)))
        .collect()
}

fn step_line(block: &Block, scrub: &Scrub<'_>) -> Option<String> {
    let BlockKind::Tool {
        name,
        input_preview,
        is_error,
        output_preview,
        facts,
        ..
    } = &block.kind
    else {
        return None;
    };
    let step = ToolStep {
        name: name.clone(),
        input_preview: input_preview.clone(),
        is_error: *is_error,
        output_preview: output_preview.clone(),
        exit_code: facts.exit_code,
    };

    Some(clean(&tool_line(&step, scrub.cwd), scrub))
}

#[derive(Default)]
struct Open {
    user: String,
    steps: Vec<String>,
    reply: Option<String>,
}

fn steps_text(steps: &[String]) -> Option<String> {
    if steps.is_empty() {
        return None;
    }

    let steps = merge_edits(steps);
    let mut lines: Vec<String> = steps
        .iter()
        .take(MAX_STEPS)
        .map(|line| format!("- {line}"))
        .collect();

    if steps.len() > MAX_STEPS {
        lines.push(format!("- … and {} more steps", steps.len() - MAX_STEPS));
    }

    Some(format!("Steps:\n{}", lines.join("\n")))
}

fn close(open: Open) -> TurnText {
    let reply = open.reply.map(|text| format!("Assistant:\n{text}"));
    let answer = [steps_text(&open.steps), reply]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n\n");

    TurnText {
        user: open.user,
        answer: (!answer.is_empty()).then_some(answer),
    }
}

/* command being sent is not a turn yet */
pub fn turn_texts(
    blocks: &[Block],
    scrub: &Scrub<'_>,
    exclude: Option<CommandId>,
    after_ordinal: u64,
) -> Vec<TurnText> {
    let mut turns = Vec::new();
    let mut open: Option<Open> = None;

    for block in blocks.iter().filter(|block| is_visible(block)) {
        if let BlockKind::UserText {
            text, attachments, ..
        } = &block.kind
        {
            /* send must not cut earlier turn's late reply */
            if exclude.is_some() && block.command_id == exclude {
                continue;
            }

            turns.extend(open.take().map(close));

            if block.ordinal > after_ordinal {
                open = Some(Open {
                    user: format!(
                        "User:\n{}{}",
                        clean(text, scrub),
                        image_notes(attachments, scrub)
                    ),
                    ..Open::default()
                });
            }

            continue;
        }

        let Some(turn) = open.as_mut() else {
            continue;
        };

        match &block.kind {
            BlockKind::AssistantText { text } if !text.trim().is_empty() => {
                turn.reply = Some(clean(text, scrub));
            }
            BlockKind::Tool { .. } => turn.steps.extend(step_line(block, scrub)),
            _ => {}
        }
    }

    turns.extend(open.map(close));

    turns
}

#[cfg(test)]
#[path = "handoff-turns-tests.rs"]
mod tests;
