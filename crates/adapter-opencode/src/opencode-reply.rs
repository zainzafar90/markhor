#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    Length(usize),
    Chunked,
    UntilClose,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    pub status: u16,
    pub framing: Framing,
    pub body_start: usize,
}

/* None until the blank line arrives */
pub fn parse_head(bytes: &[u8]) -> Result<Option<Head>, String> {
    let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") else {
        return Ok(None);
    };

    let text = std::str::from_utf8(&bytes[..end]).map_err(|_| "reply head is not UTF-8")?;
    let mut lines = text.split("\r\n");

    let status = lines
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| format!("bad status line in {text:.80}"))?;

    let mut framing = Framing::UntilClose;

    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };

        let value = value.trim();

        if name.eq_ignore_ascii_case("transfer-encoding") && value.contains("chunked") {
            framing = Framing::Chunked;
        } else if name.eq_ignore_ascii_case("content-length") && framing != Framing::Chunked {
            let length = value.parse().map_err(|_| "bad content-length")?;

            framing = Framing::Length(length);
        }
    }

    Ok(Some(Head {
        status,
        framing,
        body_start: end + 4,
    }))
}

#[derive(Debug, Default)]
pub struct Dechunker {
    raw: Vec<u8>,
    pub done: bool,
}

impl Dechunker {
    /* returns only fully received chunks */
    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<u8>, String> {
        self.raw.extend_from_slice(bytes);

        let mut decoded = Vec::new();

        while !self.done {
            let Some(line_end) = self.raw.windows(2).position(|window| window == b"\r\n") else {
                break;
            };

            let size_text = std::str::from_utf8(&self.raw[..line_end]).map_err(|_| "bad chunk")?;
            let size_text = size_text.split(';').next().unwrap_or("").trim();
            let size = usize::from_str_radix(size_text, 16)
                .map_err(|_| format!("bad chunk size {size_text:.20}"))?;

            let chunk_end = line_end + 2 + size;

            if size == 0 {
                self.done = true;
                self.raw.clear();

                break;
            }

            if self.raw.len() < chunk_end + 2 {
                break;
            }

            decoded.extend_from_slice(&self.raw[line_end + 2..chunk_end]);
            self.raw.drain(..chunk_end + 2);
        }

        Ok(decoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_reads_status_and_framing() {
        let raw = b"HTTP/1.1 201 Created\r\nContent-Length: 2\r\n\r\n{}";
        let head = parse_head(raw).unwrap().unwrap();

        assert_eq!(head.status, 201);
        assert_eq!(head.framing, Framing::Length(2));
        assert_eq!(&raw[head.body_start..], b"{}");

        let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";

        assert_eq!(
            parse_head(chunked).unwrap().unwrap().framing,
            Framing::Chunked
        );
        assert_eq!(parse_head(b"HTTP/1.1 200 OK\r\n").unwrap(), None);
        assert!(parse_head(b"garbage\r\n\r\n").is_err());
    }

    #[test]
    fn chunks_decode_across_split_reads() {
        let mut chunks = Dechunker::default();

        let first = chunks.push(b"5\r\nhel").unwrap();
        let second = chunks.push(b"lo\r\n6;x=1\r\n world\r\n").unwrap();
        let last = chunks.push(b"0\r\n\r\n").unwrap();

        assert!(first.is_empty());
        assert_eq!(second, b"hello world");
        assert!(last.is_empty());
        assert!(chunks.done);
        assert!(Dechunker::default().push(b"zz\r\n").is_err());
    }
}
