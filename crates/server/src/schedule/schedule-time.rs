use jiff::civil::{Date, DateTime};
use jiff::tz::{AmbiguousOffset, TimeZone};
use jiff::{Span, Timestamp};
use zenro_contract::schedule_plan::{MAX_EVERY_MINUTES, MIN_EVERY_MINUTES, Schedule};

use crate::op_error::OpError;

/* a weekday list repeats within a week */
const DAYS_BACK: i32 = 8;

pub fn parse_zone(name: &str) -> Result<TimeZone, OpError> {
    TimeZone::get(name)
        .map_err(|_| OpError::invalid(format!("unknown time zone {name:?}; use an IANA name")))
}

/* hour 0-23 in one or two digits, minute in two: T3's pattern */
pub fn parse_time_of_day(text: &str) -> Option<(i8, i8)> {
    let (hour, minute) = text.split_once(':')?;
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());

    if !(1..=2).contains(&hour.len()) || minute.len() != 2 || !digits(hour) || !digits(minute) {
        return None;
    }

    let (hour, minute) = (hour.parse::<i8>().ok()?, minute.parse::<i8>().ok()?);

    ((0..24).contains(&hour) && (0..60).contains(&minute)).then_some((hour, minute))
}

fn parse_local(text: &str) -> Result<DateTime, OpError> {
    let shaped = text.len() == 16 && text.as_bytes().get(10) == Some(&b'T');

    if !shaped {
        return Err(OpError::invalid("a once time is YYYY-MM-DDTHH:MM"));
    }

    text.parse::<DateTime>()
        .map_err(|_| OpError::invalid(format!("{text:?} is not a real date and time")))
}

pub fn check_schedule(schedule: &Schedule, zone: &TimeZone) -> Result<(), OpError> {
    match schedule {
        Schedule::Once { at } => resolve(zone, parse_local(at)?).map(|_| ()),
        Schedule::AtTime { time, weekdays } => {
            if parse_time_of_day(time).is_none() {
                return Err(OpError::invalid("a time is HH:MM, 00:00 to 23:59"));
            }

            if weekdays.iter().any(|day| *day > 6) {
                return Err(OpError::invalid("weekdays are 0 (Sunday) to 6 (Saturday)"));
            }

            Ok(())
        }
        Schedule::Every { minutes } => {
            if !(MIN_EVERY_MINUTES..=MAX_EVERY_MINUTES).contains(minutes) {
                return Err(OpError::invalid(format!(
                    "every N is {MIN_EVERY_MINUTES} to {MAX_EVERY_MINUTES} minutes"
                )));
            }

            Ok(())
        }
    }
}

/* a gap runs at its first valid minute, a fold at its first pass */
fn resolve(zone: &TimeZone, local: DateTime) -> Result<i64, OpError> {
    let ambiguous = zone.to_ambiguous_timestamp(local);
    let range = |_| OpError::invalid("that time is out of range");

    match ambiguous.offset() {
        AmbiguousOffset::Unambiguous { .. } => ambiguous
            .compatible()
            .map(|ts| ts.as_second())
            .map_err(range),
        AmbiguousOffset::Fold { .. } => ambiguous.earlier().map(|ts| ts.as_second()).map_err(range),
        AmbiguousOffset::Gap { .. } => {
            let shifted = ambiguous.compatible().map_err(range)?;
            let start = zone.preceding(shifted).next();

            Ok(start.map_or(shifted, |edge| edge.timestamp()).as_second())
        }
    }
}

fn day_candidate(
    zone: &TimeZone,
    today: Date,
    offset: i32,
    time: (i8, i8),
    weekdays: &[u8],
) -> Result<Option<i64>, OpError> {
    let day = today
        .checked_add(Span::new().days(offset))
        .map_err(|_| OpError::invalid("that date is out of range"))?;
    let weekday = u8::try_from(day.weekday().to_sunday_zero_offset())
        .map_err(|_| OpError::invalid("weekday out of range"))?;
    let listed = weekdays.is_empty() || weekdays.contains(&weekday);

    if !listed {
        return Ok(None);
    }

    resolve(zone, day.at(time.0, time.1, 0, 0)).map(Some)
}

fn local_today(zone: &TimeZone, at: i64) -> Result<Date, OpError> {
    let stamp = Timestamp::from_second(at).map_err(|_| OpError::invalid("time out of range"))?;

    Ok(zone.to_datetime(stamp).date())
}

fn at_time_parts(time: &str) -> Result<(i8, i8), OpError> {
    parse_time_of_day(time).ok_or_else(|| OpError::invalid("a time is HH:MM, 00:00 to 23:59"))
}

/* the first run strictly after the given second */
pub fn next_due(
    schedule: &Schedule,
    zone: &TimeZone,
    anchor: i64,
    after: i64,
) -> Result<Option<i64>, OpError> {
    match schedule {
        Schedule::Once { at } => {
            let due = resolve(zone, parse_local(at)?)?;

            Ok((due > after).then_some(due))
        }
        Schedule::AtTime { time, weekdays } => {
            let time = at_time_parts(time)?;
            let today = local_today(zone, after)?;

            for offset in -1..=DAYS_BACK {
                let found = day_candidate(zone, today, offset, time, weekdays)?;

                if let Some(due) = found.filter(|due| *due > after) {
                    return Ok(Some(due));
                }
            }

            Ok(None)
        }
        Schedule::Every { minutes } => {
            let step = i64::from(*minutes) * 60;
            let passed = (after - anchor).div_euclid(step) + 1;

            Ok(Some(anchor + passed.max(1) * step))
        }
    }
}

/* the newest run at or before now; none if never due yet */
pub fn latest_due(
    schedule: &Schedule,
    zone: &TimeZone,
    anchor: i64,
    now: i64,
) -> Result<Option<i64>, OpError> {
    match schedule {
        Schedule::Once { at } => {
            let due = resolve(zone, parse_local(at)?)?;

            Ok((due <= now).then_some(due))
        }
        Schedule::AtTime { time, weekdays } => {
            let time = at_time_parts(time)?;
            let today = local_today(zone, now)?;

            for offset in (-DAYS_BACK..=1).rev() {
                let found = day_candidate(zone, today, offset, time, weekdays)?;

                if let Some(due) = found.filter(|due| *due <= now) {
                    return Ok(Some(due));
                }
            }

            Ok(None)
        }
        Schedule::Every { minutes } => {
            let step = i64::from(*minutes) * 60;
            let passed = (now - anchor).div_euclid(step);

            Ok((passed >= 1).then_some(anchor + passed * step))
        }
    }
}

#[cfg(test)]
#[path = "schedule-time-tests.rs"]
mod tests;
