/* 1 token per 4 bytes */
pub const BYTES_PER_TOKEN: usize = 4;

pub const DEFAULT_BUDGET_TOKENS: u64 = 16_000;

/* kept free for the line that says turns were left out */
/* reserved so the omitted note still fits */
const OMITTED_NOTE: &str = " Some older turns are left out.";

/* one turn, already redacted and rendered */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnText {
    pub user: String,
    pub answer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brief {
    pub text: String,
    pub tokens: u64,
    pub omitted_turns: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Built {
    /* no turns to hand over */
    Nothing,
    Brief(Brief),
    /* the first and latest messages alone do not fit */
    TooLong,
}

pub fn tokens_of(text: &str) -> u64 {
    text.len().div_ceil(BYTES_PER_TOKEN) as u64
}

/* never more than a quarter of the window */
pub fn budget_tokens(window_tokens: Option<u64>) -> u64 {
    window_tokens.map_or(DEFAULT_BUDGET_TOKENS, |window| {
        DEFAULT_BUDGET_TOKENS.min(window / 4)
    })
}

struct Picked {
    user: Vec<bool>,
    answer: Vec<bool>,
    extras: bool,
}

struct Fit {
    left: usize,
}

impl Fit {
    fn take(&mut self, item: &str) -> bool {
        let cost = item.len() + 2;

        if cost > self.left {
            return false;
        }

        self.left -= cost;

        true
    }
}

fn answer_text(turn: &TurnText) -> Option<&str> {
    turn.answer.as_deref().filter(|text| !text.is_empty())
}

/* first message, latest message, latest answer, extras, older turns newest first, first answer */
fn pick(turns: &[TurnText], extras: Option<&str>, mut fit: Fit) -> Option<Picked> {
    let last = turns.len() - 1;
    let mut picked = Picked {
        user: vec![false; turns.len()],
        answer: vec![false; turns.len()],
        extras: false,
    };

    for index in [0, last] {
        if !picked.user[index] {
            if !fit.take(&turns[index].user) {
                return None;
            }

            picked.user[index] = true;
        }
    }

    if let Some(text) = answer_text(&turns[last]) {
        picked.answer[last] = fit.take(text);
    }

    if let Some(text) = extras {
        picked.extras = fit.take(text);
    }

    for index in (1..last).rev() {
        let unit = format!(
            "{}\n\n{}",
            turns[index].user,
            answer_text(&turns[index]).unwrap_or("")
        );
        let both = answer_text(&turns[index]).is_some();

        if fit.take(if both { &unit } else { &turns[index].user }) {
            picked.user[index] = true;
            picked.answer[index] = both;
        }
    }

    if last > 0
        && let Some(text) = answer_text(&turns[0])
    {
        picked.answer[0] = fit.take(text);
    }

    Some(picked)
}

fn assemble(header: &str, turns: &[TurnText], extras: Option<&str>, picked: &Picked) -> String {
    let mut parts = vec![header.to_owned()];

    if let (true, Some(text)) = (picked.extras, extras) {
        parts.push(text.to_owned());
    }

    for (index, turn) in turns.iter().enumerate() {
        if picked.user[index] {
            parts.push(turn.user.clone());
        }

        if let (true, Some(text)) = (picked.answer[index], answer_text(turn)) {
            parts.push(text.to_owned());
        }
    }

    parts.join("\n\n")
}

pub fn build_brief(
    header: &str,
    turns: &[TurnText],
    extras: Option<&str>,
    budget_tokens: u64,
) -> Built {
    if turns.is_empty() {
        return Built::Nothing;
    }

    let budget = (budget_tokens as usize).saturating_mul(BYTES_PER_TOKEN);
    let left = budget.saturating_sub(header.len() + OMITTED_NOTE.len());
    let Some(picked) = pick(turns, extras, Fit { left }) else {
        return Built::TooLong;
    };
    let omitted = turns
        .iter()
        .enumerate()
        .filter(|(index, _)| !picked.user[*index] && !picked.answer[*index])
        .count();
    let header = if omitted > 0 {
        format!("{header}{OMITTED_NOTE}")
    } else {
        header.to_owned()
    };
    let text = assemble(&header, turns, extras, &picked);

    Built::Brief(Brief {
        tokens: tokens_of(&text),
        text,
        omitted_turns: omitted as u64,
    })
}

#[cfg(test)]
#[path = "handoff-brief-tests.rs"]
mod tests;
