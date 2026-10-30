use jiff::Timestamp;
use markhor_contract::schedule_plan::Schedule;

use super::*;

fn at(text: &str) -> i64 {
    text.parse::<Timestamp>().unwrap().as_second()
}

fn daily(time: &str, weekdays: &[u8]) -> Schedule {
    Schedule::AtTime {
        time: time.to_owned(),
        weekdays: weekdays.to_vec(),
    }
}

fn new_york() -> jiff::tz::TimeZone {
    parse_zone("America/New_York").unwrap()
}

#[test]
fn nine_local_stays_nine_local_when_the_clocks_spring_forward() {
    let zone = new_york();
    let plan = daily("09:00", &[]);
    let before = next_due(&plan, &zone, 0, at("2026-03-07T00:00:00Z")).unwrap();
    let after = next_due(&plan, &zone, 0, at("2026-03-08T00:00:00Z")).unwrap();

    assert_eq!(before, Some(at("2026-03-07T14:00:00Z")));
    assert_eq!(after, Some(at("2026-03-08T13:00:00Z")));
}

#[test]
fn a_time_inside_the_spring_forward_gap_runs_at_the_next_valid_minute() {
    let zone = new_york();
    let plan = daily("02:30", &[]);
    let due = next_due(&plan, &zone, 0, at("2026-03-08T00:00:00Z")).unwrap();

    assert_eq!(due, Some(at("2026-03-08T07:00:00Z")));
}

#[test]
fn a_repeated_hour_runs_once_at_its_first_pass() {
    let zone = new_york();
    let plan = daily("01:30", &[]);
    let first = next_due(&plan, &zone, 0, at("2026-11-01T00:00:00Z")).unwrap();
    let second = next_due(&plan, &zone, 0, at("2026-11-01T05:30:00Z")).unwrap();

    assert_eq!(first, Some(at("2026-11-01T05:30:00Z")));
    assert_eq!(second, Some(at("2026-11-02T06:30:00Z")));
}

#[test]
fn weekday_lists_skip_the_weekend() {
    let zone = parse_zone("UTC").unwrap();
    let plan = daily("09:00", &[1, 2, 3, 4, 5]);
    let friday = at("2026-10-23T09:00:00Z");
    let due = next_due(&plan, &zone, 0, friday).unwrap();

    assert_eq!(due, Some(at("2026-10-26T09:00:00Z")));
}

#[test]
fn the_latest_due_before_today_s_time_is_yesterday_s() {
    let zone = parse_zone("UTC").unwrap();
    let plan = daily("09:00", &[]);
    let due = latest_due(&plan, &zone, 0, at("2026-10-26T08:59:00Z")).unwrap();

    assert_eq!(due, Some(at("2026-10-25T09:00:00Z")));
}

#[test]
fn the_latest_due_over_a_long_outage_is_the_most_recent_weekday() {
    let zone = parse_zone("UTC").unwrap();
    let plan = daily("09:00", &[1]);
    let due = latest_due(&plan, &zone, 0, at("2026-10-30T12:00:00Z")).unwrap();

    assert_eq!(due, Some(at("2026-10-26T09:00:00Z")));
}

#[test]
fn every_n_follows_its_grid_not_the_finish_time() {
    let zone = parse_zone("UTC").unwrap();
    let plan = Schedule::Every { minutes: 30 };
    let anchor = at("2026-10-26T10:00:00Z");
    let late = at("2026-10-26T11:47:00Z");

    assert_eq!(
        latest_due(&plan, &zone, anchor, late).unwrap(),
        Some(at("2026-10-26T11:30:00Z"))
    );
    assert_eq!(
        next_due(&plan, &zone, anchor, late).unwrap(),
        Some(at("2026-10-26T12:00:00Z"))
    );
}

#[test]
fn every_n_has_nothing_due_before_its_first_step() {
    let zone = parse_zone("UTC").unwrap();
    let plan = Schedule::Every { minutes: 15 };
    let anchor = at("2026-10-26T10:00:00Z");

    assert_eq!(
        latest_due(&plan, &zone, anchor, anchor + 899).unwrap(),
        None
    );
    assert_eq!(
        next_due(&plan, &zone, anchor, anchor - 60).unwrap(),
        Some(anchor + 900)
    );
}

#[test]
fn a_once_time_in_the_past_has_no_next_run_but_is_the_latest() {
    let zone = parse_zone("UTC").unwrap();
    let plan = Schedule::Once {
        at: "2026-10-26T09:00".to_owned(),
    };
    let now = at("2026-10-26T09:30:00Z");

    assert_eq!(next_due(&plan, &zone, 0, now).unwrap(), None);
    assert_eq!(
        latest_due(&plan, &zone, 0, now).unwrap(),
        Some(at("2026-10-26T09:00:00Z"))
    );
}

#[test]
fn a_zone_the_database_does_not_know_is_refused() {
    assert!(parse_zone("Mars/Olympus").is_err());
    assert!(parse_zone("").is_err());
}

#[test]
fn malformed_times_and_weekdays_are_refused() {
    let zone = parse_zone("UTC").unwrap();

    for time in ["24:00", "9:60", "0900", "09:00:00", "-1:00"] {
        assert!(check_schedule(&daily(time, &[]), &zone).is_err(), "{time}");
    }

    assert!(check_schedule(&daily("09:00", &[7]), &zone).is_err());
    assert!(check_schedule(&daily("9:05", &[0, 6]), &zone).is_ok());
}

#[test]
fn every_n_below_fifteen_minutes_or_above_a_week_is_refused() {
    let zone = parse_zone("UTC").unwrap();

    assert!(check_schedule(&Schedule::Every { minutes: 14 }, &zone).is_err());
    assert!(check_schedule(&Schedule::Every { minutes: 15 }, &zone).is_ok());
    assert!(check_schedule(&Schedule::Every { minutes: 10_081 }, &zone).is_err());
}

#[test]
fn a_once_date_that_does_not_exist_is_refused() {
    let zone = parse_zone("UTC").unwrap();
    let plan = Schedule::Once {
        at: "2026-02-30T09:00".to_owned(),
    };

    assert!(check_schedule(&plan, &zone).is_err());
}
