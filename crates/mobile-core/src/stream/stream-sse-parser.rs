#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SseRecord {
    Message {
        id: Option<String>,
        event: String,
        data: String,
    },
    Comment(String),
}

struct Pending {
    id: Option<String>,
    event: String,
    data: Vec<String>,
}

impl Pending {
    fn empty() -> Self {
        Self {
            id: None,
            event: "message".to_owned(),
            data: Vec::new(),
        }
    }
}

/* incremental parser per the WHATWG event-stream format */
pub struct SseParser {
    buffer: String,
    /* a UTF-8 character cut by a chunk edge */
    tail: Vec<u8>,
    pending: Pending,
}

fn apply_field(pending: &mut Pending, line: &str) {
    let (field, raw) = line.split_once(':').unwrap_or((line, ""));
    let value = raw.strip_prefix(' ').unwrap_or(raw);

    match field {
        "data" => pending.data.push(value.to_owned()),
        "event" => pending.event = value.to_owned(),
        "id" if !value.contains('\0') => pending.id = Some(value.to_owned()),
        _ => {}
    }
}

/* \r\n, \r and \n all end a line; the last piece is unfinished */
fn split_lines(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let (mut start, mut at) = (0, 0);

    while at < bytes.len() {
        match bytes[at] {
            b'\n' => {
                lines.push(&text[start..at]);
                at += 1;
                start = at;
            }
            b'\r' => {
                lines.push(&text[start..at]);
                at += if bytes.get(at + 1) == Some(&b'\n') {
                    2
                } else {
                    1
                };
                start = at;
            }
            _ => at += 1,
        }
    }

    lines.push(&text[start..]);
    lines
}

impl SseParser {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            tail: Vec::new(),
            pending: Pending::empty(),
        }
    }

    pub fn feed_bytes(&mut self, bytes: &[u8]) -> Vec<SseRecord> {
        self.tail.extend_from_slice(bytes);

        let valid = match std::str::from_utf8(&self.tail) {
            Ok(_) => self.tail.len(),
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            Err(_) => self.tail.len(),
        };
        let rest = self.tail.split_off(valid);
        let text = String::from_utf8_lossy(&self.tail).into_owned();

        self.tail = rest;
        self.feed(&text)
    }

    pub fn feed(&mut self, chunk: &str) -> Vec<SseRecord> {
        self.buffer.push_str(chunk);

        /* a trailing \r may pair with the next \n */
        let hold = self.buffer.ends_with('\r');
        let text = if hold {
            &self.buffer[..self.buffer.len() - 1]
        } else {
            &self.buffer[..]
        };
        let mut lines: Vec<String> = split_lines(text).into_iter().map(str::to_owned).collect();
        let rest = lines.pop().unwrap_or_default();
        let mut records = Vec::new();

        self.buffer = if hold { format!("{rest}\r") } else { rest };

        for line in lines {
            self.take_line(&mut records, &line);
        }

        records
    }

    fn take_line(&mut self, records: &mut Vec<SseRecord>, line: &str) {
        if line.is_empty() {
            let pending = std::mem::replace(&mut self.pending, Pending::empty());

            if !pending.data.is_empty() {
                records.push(SseRecord::Message {
                    id: pending.id,
                    event: pending.event,
                    data: pending.data.join("\n"),
                });
            }

            return;
        }

        if let Some(comment) = line.strip_prefix(':') {
            records.push(SseRecord::Comment(comment.trim().to_owned()));
            return;
        }

        apply_field(&mut self.pending, line);
    }
}

#[cfg(test)]
#[path = "stream-sse-parser-tests.rs"]
mod tests;
