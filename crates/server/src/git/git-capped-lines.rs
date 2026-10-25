#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
}

/* newline-split lines; a long line keeps its first max_line bytes */
pub struct Lines {
    line: Vec<u8>,
    max_line: usize,
}

impl Lines {
    pub fn new(max_line: usize) -> Self {
        Self {
            line: Vec::new(),
            max_line,
        }
    }

    pub fn feed(&mut self, chunk: &[u8], sink: &mut impl FnMut(&[u8]) -> Flow) -> Flow {
        for part in chunk.split_inclusive(|byte| *byte == b'\n') {
            let complete = part.last() == Some(&b'\n');
            let body = if complete {
                &part[..part.len() - 1]
            } else {
                part
            };
            let room = self.max_line.saturating_sub(self.line.len());

            self.line.extend_from_slice(&body[..body.len().min(room)]);

            if complete {
                let flow = sink(&self.line);

                self.line.clear();

                if flow == Flow::Stop {
                    return Flow::Stop;
                }
            }
        }

        Flow::Continue
    }

    /* the last line may have no newline */
    pub fn finish(&mut self, sink: &mut impl FnMut(&[u8]) -> Flow) {
        if !self.line.is_empty() {
            sink(&self.line);
            self.line.clear();
        }
    }
}
