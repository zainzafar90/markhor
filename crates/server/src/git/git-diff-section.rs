use markhor_contract::git::DIFF_FILE_PATCH_CAP_BYTES;

use crate::git::diff_header::header_path;

/* text dropped past the patch cap */
#[derive(Debug, Default)]
pub struct Section {
    pub path: String,
    pub text: Option<String>,
    pub bytes: u64,
    pub binary: bool,
}

impl Section {
    /* typechange prints two sections per path */
    fn absorb(&mut self, other: Section) {
        self.bytes += other.bytes;
        self.binary |= other.binary;
        self.text = match (self.text.take(), other.text) {
            (Some(mut first), Some(second)) => {
                first.push_str(&second);

                Some(first)
            }
            _ => None,
        };
    }
}

#[derive(Debug, Default)]
pub struct Facts {
    pub old_path: Option<String>,
    pub renamed: bool,
    pub added: bool,
    pub deleted: bool,
    pub additions: u32,
    pub deletions: u32,
}

#[derive(Default)]
pub struct Accumulator {
    pub header: String,
    rename_to: Option<String>,
    in_hunks: bool,
    overflow: bool,
    buffer: Vec<u8>,
    section: Section,
    facts: Facts,
}

impl Accumulator {
    pub fn new(header: &[u8]) -> Self {
        Self {
            header: record_text(header),
            ..Self::default()
        }
    }

    /* the line still carries its newline */
    pub fn push(&mut self, line: &[u8]) {
        self.feed(line, b"");
    }

    /* the line came without its newline */
    pub fn push_bare(&mut self, line: &[u8]) {
        self.feed(line, b"\n");
    }

    fn feed(&mut self, line: &[u8], newline: &[u8]) {
        if !self.in_hunks {
            self.read_meta(line);

            if !line.starts_with(b"@@") {
                return;
            }

            self.in_hunks = true;
        }

        self.section.bytes += (line.len() + newline.len()) as u64;

        match line.first() {
            Some(b'+') => self.facts.additions += 1,
            Some(b'-') => self.facts.deletions += 1,
            _ => {}
        }

        if self.overflow {
            return;
        }

        if self.section.bytes > DIFF_FILE_PATCH_CAP_BYTES {
            self.overflow = true;
            self.buffer = Vec::new();
        } else {
            self.buffer.extend_from_slice(line);
            self.buffer.extend_from_slice(newline);
        }
    }

    /* a line past the cap: only its length is kept */
    pub fn skipped(&mut self, extra: u64) {
        if extra == 0 || !self.in_hunks {
            return;
        }

        self.section.bytes += extra;
        self.mark_partial();
    }

    /* the stream stopped inside this file's patch */
    pub fn mark_partial(&mut self) {
        self.overflow = true;
        self.buffer = Vec::new();
    }

    fn read_meta(&mut self, line: &[u8]) {
        let text = record_text;

        if line.starts_with(b"Binary files") || line.starts_with(b"GIT binary patch") {
            self.section.binary = true;
        } else if line.starts_with(b"new file mode") {
            self.facts.added = true;
        } else if line.starts_with(b"deleted file mode") {
            self.facts.deleted = true;
        } else if let Some(from) = line.strip_prefix(b"rename from ") {
            self.facts.old_path = Some(text(from));
        } else if let Some(to) = line.strip_prefix(b"rename to ") {
            self.rename_to = Some(text(to));
        }
    }

    pub fn finish(self) -> std::io::Result<Section> {
        let path = header_path(&self.header, self.rename_to.as_deref()).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("cannot read the path in diff header {:?}", self.header),
            )
        })?;

        Ok(self.close(path).0)
    }

    pub fn finish_lenient(self) -> (Section, Facts) {
        let path = header_path(&self.header, self.rename_to.as_deref())
            .unwrap_or_else(|| self.header.clone());

        self.close(path)
    }

    fn close(mut self, path: String) -> (Section, Facts) {
        if !self.overflow {
            self.section.text = Some(String::from_utf8_lossy(&self.buffer).into_owned());
        }

        self.section.path = path;
        self.facts.renamed = self.rename_to.is_some();

        (self.section, self.facts)
    }
}

/* only the record's newline goes; a name may end in a space */
fn record_text(line: &[u8]) -> String {
    let body = line.strip_suffix(b"\n").unwrap_or(line);

    String::from_utf8_lossy(body).into_owned()
}

pub fn add(sections: &mut Vec<Section>, next: Section) {
    match sections.last_mut() {
        Some(last) if last.path == next.path => last.absorb(next),
        _ => sections.push(next),
    }
}
