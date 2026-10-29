#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub body: Option<String>,
    pub raw: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub body: String,
    pub retry_after_ms: Option<u64>,
}

impl Request {
    pub fn get(path: String) -> Self {
        Self {
            method: Method::Get,
            path,
            body: None,
            raw: None,
        }
    }

    pub fn post(path: String, body: String) -> Self {
        Self {
            method: Method::Post,
            path,
            body: Some(body),
            raw: None,
        }
    }

    pub fn put_bytes(path: String, raw: Vec<u8>) -> Self {
        Self {
            method: Method::Put,
            path,
            body: None,
            raw: Some(raw),
        }
    }
}
