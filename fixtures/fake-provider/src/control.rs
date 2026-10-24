#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Barrier {
    BeforeAccept,
    BeforeAck,
    Approval,
    BeforeEffect,
    AfterEffect,
    BeforeTerminal,
}

impl Barrier {
    pub fn name(self) -> &'static str {
        match self {
            Self::BeforeAccept => "before_accept",
            Self::BeforeAck => "before_ack",
            Self::Approval => "approval",
            Self::BeforeEffect => "before_effect",
            Self::AfterEffect => "after_effect",
            Self::BeforeTerminal => "before_terminal",
        }
    }

    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "before_accept" => Ok(Self::BeforeAccept),
            "before_ack" => Ok(Self::BeforeAck),
            "approval" => Ok(Self::Approval),
            "before_effect" => Ok(Self::BeforeEffect),
            "after_effect" => Ok(Self::AfterEffect),
            "before_terminal" => Ok(Self::BeforeTerminal),
            _ => Err("unknown barrier".into()),
        }
    }
}

pub enum Control {
    Submit { command_id: u64, approval: bool },
    Release(Barrier),
    DropAck,
    Decide { request_id: u64, allow: bool },
    Crash,
    Quit,
}

impl Control {
    pub fn parse(line: &str) -> Result<Self, String> {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            ["submit", id, mode @ ("plain" | "approval")] => Ok(Self::Submit {
                command_id: number(id)?,
                approval: *mode == "approval",
            }),
            ["release", barrier] => Ok(Self::Release(Barrier::parse(barrier)?)),
            [decision @ ("approve" | "deny"), id] => Ok(Self::Decide {
                request_id: number(id)?,
                allow: *decision == "approve",
            }),
            ["drop_ack"] => Ok(Self::DropAck),
            ["crash"] => Ok(Self::Crash),
            ["quit"] => Ok(Self::Quit),
            _ => Err("invalid control command".into()),
        }
    }
}

fn number(value: &str) -> Result<u64, String> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("expected an unsigned decimal integer".into());
    }

    value.parse().map_err(|_| "integer out of range".into())
}
