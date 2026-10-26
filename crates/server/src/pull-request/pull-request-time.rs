pub fn parse_iso(text: &str) -> Option<i64> {
    let body = text.strip_suffix('Z')?;
    let (date, time) = body.split_once('T')?;
    let time = time.split('.').next()?;
    let mut date = date.split('-');
    let mut time = time.split(':');
    let year: i64 = number(date.next()?)?;
    let month: i64 = number(date.next()?)?;
    let day: i64 = number(date.next()?)?;
    let hour: i64 = number(time.next()?)?;
    let minute: i64 = number(time.next()?)?;
    let second: i64 = number(time.next()?)?;

    if date.next().is_some() || time.next().is_some() {
        return None;
    }

    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }

    Some(days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn number(text: &str) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    text.parse().ok()
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted = (month + 9) % 12;
    let day_of_year = (153 * shifted + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_shifted + 2) / 5 + 1;
    let month = if month_shifted < 10 {
        month_shifted + 3
    } else {
        month_shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    (year, month, day)
}

pub fn format_iso(epoch: i64) -> String {
    let (year, month, day) = civil_from_days(epoch.div_euclid(86_400));
    let seconds = epoch.rem_euclid(86_400);

    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3_600,
        seconds % 3_600 / 60,
        seconds % 60
    )
}

pub fn duration_ms(start: &str, end: &str) -> Option<u64> {
    let seconds = parse_iso(end)? - parse_iso(start)?;

    u64::try_from(seconds).ok().map(|seconds| seconds * 1_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_instant_parses_to_its_epoch_second() {
        assert_eq!(parse_iso("2026-10-26T09:15:00Z"), Some(1_793_006_100));
        assert_eq!(parse_iso("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_iso("2026-10-26T09:15:00.250Z"), Some(1_793_006_100));
    }

    #[test]
    fn text_that_is_not_utc_iso_never_parses() {
        for text in [
            "",
            "yesterday",
            "2026-10-26",
            "2026-10-26T09:15:00+01:00",
            "2026-13-26T09:15:00Z",
        ] {
            assert_eq!(parse_iso(text), None, "{text}");
        }
    }

    #[test]
    fn format_reads_back_what_parse_read() {
        for epoch in [0, 1_793_006_100, 951_782_400, 4_102_444_800] {
            assert_eq!(parse_iso(&format_iso(epoch)), Some(epoch));
        }

        assert_eq!(format_iso(1_793_006_100), "2026-10-26T09:15:00Z");
    }

    #[test]
    fn duration_is_end_minus_start_and_null_when_it_cannot_be_told() {
        let start = "2026-10-26T09:00:00Z";

        assert_eq!(duration_ms(start, "2026-10-26T09:01:31Z"), Some(91_000));
        assert_eq!(duration_ms(start, "2026-10-26T08:59:00Z"), None);
        assert_eq!(duration_ms(start, ""), None);
    }
}
