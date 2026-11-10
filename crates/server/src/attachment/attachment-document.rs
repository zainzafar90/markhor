use std::io::Read;
use std::path::Path;

use serde_json::Value;

use super::text::{TextError, read_text};

/* ported from T3 Code (MIT): apps/server/src/provider/documentTextWorker.ts */
const MAX_INPUT: usize = 16 * 1024 * 1024;
/* zip entry cap; bounds expansion */
const MAX_PART: u64 = 8 * 1024 * 1024;
const MAX_CELLS: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    Docx,
    Notebook,
}

pub fn document_kind(name: &str) -> Option<DocumentKind> {
    match name.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
        "docx" => Some(DocumentKind::Docx),
        "ipynb" => Some(DocumentKind::Notebook),
        _ => None,
    }
}

/* output over limit is refused, never cut */
pub fn read_document(path: &Path, kind: DocumentKind, limit: usize) -> Result<String, TextError> {
    let text = match kind {
        DocumentKind::Docx => docx_text(&read_part(path, "word/document.xml")?),
        DocumentKind::Notebook => notebook_text(&read_text(path, MAX_INPUT)?)?,
    };

    if text.len() > limit {
        return Err(TextError::TooLarge { limit });
    }

    Ok(text)
}

fn read_part(path: &Path, part: &str) -> Result<String, TextError> {
    let unreadable = |why: String| TextError::Unreadable(why);
    let file = std::fs::File::open(path).map_err(|error| unreadable(error.kind().to_string()))?;
    let size = file
        .metadata()
        .map_err(|error| unreadable(error.kind().to_string()))?
        .len();

    if size > MAX_INPUT as u64 {
        return Err(TextError::TooLarge { limit: MAX_INPUT });
    }

    let mut archive =
        zip::ZipArchive::new(file).map_err(|_| unreadable("not a valid archive".to_owned()))?;
    let entry = archive
        .by_name(part)
        .map_err(|_| unreadable(format!("missing {part}")))?;
    let mut bytes = Vec::new();

    entry
        .take(MAX_PART + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| unreadable(error.kind().to_string()))?;

    if bytes.len() as u64 > MAX_PART {
        return Err(TextError::TooLarge {
            limit: MAX_PART as usize,
        });
    }

    String::from_utf8(bytes).map_err(|_| TextError::NotText)
}

/* paragraphs become lines; deleted text never shows */
pub fn docx_text(xml: &str) -> String {
    let mut out = String::new();
    let mut in_text = false;
    let mut rest = xml;

    while let Some(open) = rest.find('<') {
        if in_text {
            out.push_str(&decode_entities(&rest[..open]));
        }

        let Some(close) = rest[open..].find('>') else {
            break;
        };
        let tag = &rest[open + 1..open + close];
        let name = tag.split([' ', '/']).find(|part| !part.is_empty());
        let closing = tag.starts_with('/');
        let empty = tag.ends_with('/');

        match (name, closing) {
            (Some("w:t"), false) => in_text = !empty,
            (Some("w:t"), true) => in_text = false,
            (Some("w:p"), true) => out.push('\n'),
            (Some("w:tab"), false) => out.push('\t'),
            (Some("w:br" | "w:cr"), false) => out.push('\n'),
            _ => {}
        }

        rest = &rest[open + close + 1..];
    }

    out
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let decoded = tail
            .find(';')
            .and_then(|end| entity(&tail[1..end]).map(|ch| (ch, end)));

        match decoded {
            Some((ch, end)) => {
                out.push(ch);
                rest = &tail[end + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }

    out.push_str(rest);

    out
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };

            char::from_u32(code)
        }
    }
}

pub fn notebook_text(source: &str) -> Result<String, TextError> {
    let book: Value = serde_json::from_str(source)
        .map_err(|_| TextError::Unreadable("invalid notebook".to_owned()))?;
    let cells = book["cells"]
        .as_array()
        .ok_or_else(|| TextError::Unreadable("invalid notebook".to_owned()))?;
    let mut out = String::new();

    for (index, cell) in cells.iter().take(MAX_CELLS).enumerate() {
        let kind = if cell["cell_type"] == "code" {
            "code"
        } else {
            "markdown"
        };

        out.push_str(&format!(
            "## Cell {} ({kind})\n{}\n",
            index + 1,
            lines(&cell["source"])
        ));
        push_outputs(&mut out, &cell["outputs"]);
    }

    Ok(out)
}

fn push_outputs(out: &mut String, outputs: &Value) {
    let Some(outputs) = outputs.as_array().filter(|list| !list.is_empty()) else {
        return;
    };

    out.push_str("Output:\n");

    for output in outputs {
        if output["output_type"] == "error" {
            out.push_str(&format!(
                "{}: {}\n",
                lines(&output["ename"]),
                lines(&output["evalue"])
            ));
        } else if !output["text"].is_null() {
            out.push_str(&lines(&output["text"]));
        } else {
            out.push_str(&lines(&output["data"]["text/plain"]));
        }
    }
}

/* string or list of strings */
fn lines(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
        _ => String::new(),
    }
}

#[cfg(test)]
#[path = "attachment-document-tests.rs"]
mod tests;
