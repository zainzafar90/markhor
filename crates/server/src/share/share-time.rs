use jiff::Timestamp;
use jiff::tz::{Offset, TimeZone};

use crate::op_error::OpError;

/* "2026-10-26 09:14" in the reader's zone */
pub fn local_time(stamp: &str, offset_minutes: i32) -> Result<String, OpError> {
    let at: Timestamp = stamp
        .parse()
        .map_err(|_| OpError::Persistence(format!("stored time {stamp} is not a timestamp")))?;
    let offset = Offset::from_seconds(offset_minutes * 60)
        .map_err(|_| OpError::invalid("utc_offset_minutes is not a real zone"))?;

    Ok(at
        .to_zoned(TimeZone::fixed(offset))
        .strftime("%Y-%m-%d %H:%M")
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_moves_with_the_readers_offset() {
        assert_eq!(
            local_time("2026-10-26T09:14:30Z", 0).unwrap(),
            "2026-10-26 09:14"
        );
        assert_eq!(
            local_time("2026-10-26T01:14:00Z", -300).unwrap(),
            "2026-10-25 20:14"
        );
        assert_eq!(
            local_time("2026-10-26T23:50:00+00:00", 330).unwrap(),
            "2026-10-27 05:20"
        );
    }

    #[test]
    fn a_stored_time_that_is_not_a_timestamp_is_an_error() {
        assert!(local_time("yesterday", 0).is_err());
    }
}
