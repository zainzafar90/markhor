use zenro_contract::git::DIFF_FILE_PATCH_CAP_BYTES;

use crate::git::diff_header::header_path;

/* one file's hunks, named by its new path; text dropped past cap */
#[derive(Debug, Default)]
pub struct Section {
    pub path: String,
    pub text: Option<String>,
    pub bytes: u64,
    pub binary: bool,
}

impl Section {
    /* a typechange prints as two sections for one path */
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

#[derive(Default)]
pub struct Accumulator {
    pub header: String,
    rename_to: Option<String>,
    in_hunks: bool,
    overflow: bool,
    buffer: Vec<u8>,
    section: Section,
}

impl Accumulator {
    pub fn new(header: &[u8]) -> Self {
        Self {
            header: String::from_utf8_lossy(header).trim_end().to_owned(),
            ..Self::default()
        }
    }

    pub fn push(&mut self, line: &[u8]) {
        if !self.in_hunks {
            if line.starts_with(b"Binary files") || line.starts_with(b"GIT binary patch") {
                self.section.binary = true;
            }

            if let Some(to) = line.strip_prefix(b"rename to ") {
                self.rename_to = Some(String::from_utf8_lossy(to).trim_end().to_owned());
            }

            if !line.starts_with(b"@@") {
                return;
            }

            self.in_hunks = true;
        }

        self.section.bytes += line.len() as u64;

        if self.overflow {
            return;
        }

        if self.section.bytes > DIFF_FILE_PATCH_CAP_BYTES {
            self.overflow = true;
            self.buffer = Vec::new();
        } else {
            self.buffer.extend_from_slice(line);
        }
    }

    pub fn finish(mut self) -> std::io::Result<Section> {
        let path = header_path(&self.header, self.rename_to.as_deref()).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("cannot read the path in diff header {:?}", self.header),
            )
        })?;

        if !self.overflow {
            self.section.text = Some(String::from_utf8_lossy(&self.buffer).into_owned());
        }

        self.section.path = path;

        Ok(self.section)
    }
}

pub fn add(sections: &mut Vec<Section>, next: Section) {
    match sections.last_mut() {
        Some(last) if last.path == next.path => last.absorb(next),
        _ => sections.push(next),
    }
}
