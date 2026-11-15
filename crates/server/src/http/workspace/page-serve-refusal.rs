use axum::extract::Query;
use axum::extract::rejection::QueryRejection;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::access::rate_limit::Admission;
use crate::pages::headers::{PageMode, guard_headers};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageQuery {
    #[serde(default)]
    still: Option<u8>,
    #[serde(default)]
    t: Option<String>,
}

/* the mode, and the frame ticket if sent */
pub struct PageAsk {
    pub mode: PageMode,
    pub ticket: Option<String>,
}

/* no detail: an id is a credential */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Gone,
    Bad,
    Limited(u64),
    Failed,
}

pub fn refused(refusal: Refusal) -> Response {
    let status = match refusal {
        Refusal::Gone => StatusCode::NOT_FOUND,
        Refusal::Bad => StatusCode::BAD_REQUEST,
        Refusal::Limited(_) => StatusCode::TOO_MANY_REQUESTS,
        Refusal::Failed => StatusCode::SERVICE_UNAVAILABLE,
    };
    let mut response = status.into_response();

    guard_headers(response.headers_mut());

    if let Refusal::Limited(secs) = refusal {
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(secs));
    }

    response
}

pub fn admitted(admission: Admission) -> Result<(), Refusal> {
    match admission {
        Admission::Allowed => Ok(()),
        Admission::Limited { retry_after_secs } => Err(Refusal::Limited(retry_after_secs)),
    }
}

pub fn ask_of(query: Result<Query<PageQuery>, QueryRejection>) -> Result<PageAsk, Refusal> {
    let Query(query) = query.map_err(|_| Refusal::Bad)?;
    let mode = match query.still {
        None => PageMode::Play,
        Some(1) => PageMode::Still,
        Some(_) => return Err(Refusal::Bad),
    };

    Ok(PageAsk {
        mode,
        ticket: query.t,
    })
}

/* no Fetch Metadata over plain HTTP; tickets cover it */
pub fn framed_only(headers: &HeaderMap) -> Result<(), Refusal> {
    match headers.get("sec-fetch-dest") {
        None => Ok(()),
        Some(dest) if dest.as_bytes() == b"iframe" => Ok(()),
        Some(_) => Err(Refusal::Bad),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_dest(dest: &'static str) -> HeaderMap {
        let mut headers = HeaderMap::new();

        headers.insert("sec-fetch-dest", HeaderValue::from_static(dest));
        headers
    }

    #[test]
    fn content_loads_only_as_a_frame_where_the_browser_says() {
        assert_eq!(framed_only(&with_dest("iframe")), Ok(()));
        assert_eq!(framed_only(&HeaderMap::new()), Ok(()));

        for dest in ["document", "object", "embed", "frame", "empty", "IFRAME"] {
            assert_eq!(framed_only(&with_dest(dest)), Err(Refusal::Bad), "{dest}");
        }
    }
}
