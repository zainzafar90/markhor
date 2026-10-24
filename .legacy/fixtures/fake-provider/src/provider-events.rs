use std::io::{self, Write};

use crate::control::Barrier;

pub struct Turn {
    pub command_id: u64,
    pub run_id: u64,
    pub request_id: u64,
    pub approval: bool,
    pub barrier: Barrier,
}

impl Turn {
    pub fn event(&self, output: &mut impl Write, kind: &str, fields: &str) -> io::Result<()> {
        writeln!(
            output,
            "{{\"type\":\"{kind}\",\"command_id\":\"{}\",\"run_id\":\"{}\"{fields}}}",
            self.command_id, self.run_id
        )?;
        output.flush()
    }

    pub fn pause(&self, diagnostics: &mut impl Write) -> io::Result<()> {
        writeln!(
            diagnostics,
            "fixture.barrier {} command={} run={} request={}",
            self.barrier.name(),
            self.command_id,
            self.run_id,
            self.request_id
        )?;
        diagnostics.flush()
    }
}
