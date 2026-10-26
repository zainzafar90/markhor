use zenro_contract::share::ShareRequest;

use crate::op_error::OpError;

/* real zones run from UTC-12:00 to UTC+14:00 */
const MIN_OFFSET_MINUTES: i32 = -720;
const MAX_OFFSET_MINUTES: i32 = 840;

pub fn check_request(request: &ShareRequest) -> Result<(), OpError> {
    if !(MIN_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&request.utc_offset_minutes) {
        return Err(OpError::invalid("utc_offset_minutes is not a real zone"));
    }

    if let (Some(from), Some(to)) = (request.from_ordinal, request.to_ordinal)
        && from > to
    {
        return Err(OpError::invalid("from_ordinal must not pass to_ordinal"));
    }

    if request.include.tool_output && !request.include.tools {
        return Err(OpError::invalid("tool output needs tool steps"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use zenro_contract::share::{ShareFormat, ShareInclude};

    use super::*;

    fn request() -> ShareRequest {
        ShareRequest {
            format: ShareFormat::Markdown,
            from_ordinal: None,
            to_ordinal: None,
            include: ShareInclude {
                tools: true,
                tool_output: false,
                thinking: false,
                images: false,
                bookmarks: false,
            },
            utc_offset_minutes: 0,
            preview: false,
        }
    }

    #[test]
    fn a_plain_request_passes() {
        assert!(check_request(&request()).is_ok());
    }

    #[test]
    fn an_offset_no_zone_has_is_refused() {
        for minutes in [-721, 841] {
            let mut bad = request();

            bad.utc_offset_minutes = minutes;

            assert!(check_request(&bad).is_err(), "{minutes}");
        }
    }

    #[test]
    fn a_range_that_runs_backwards_is_refused() {
        let mut bad = request();

        bad.from_ordinal = Some(9);
        bad.to_ordinal = Some(3);

        assert!(check_request(&bad).is_err());
    }
}
