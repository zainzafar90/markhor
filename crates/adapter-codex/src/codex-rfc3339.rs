/* whole Unix seconds, fraction dropped */
pub fn unix_seconds(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();

    if bytes.len() < 20 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[13] != b':' {
        return None;
    }

    if !matches!(bytes[10], b'T' | b't' | b' ') || bytes[16] != b':' {
        return None;
    }

    let year = digits(text, 0..4)?;
    let month = digits(text, 5..7)?;
    let day = digits(text, 8..10)?;
    let hour = digits(text, 11..13)?;
    let minute = digits(text, 14..16)?;
    let second = digits(text, 17..19)?;

    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }

    if second > 60 {
        return None;
    }

    let offset = offset_seconds(skip_fraction(&text[19..])?)?;
    let days = days_from_civil(year, month, day);

    Some(days * 86_400 + hour * 3_600 + minute * 60 + second - offset)
}

fn digits(text: &str, range: std::ops::Range<usize>) -> Option<i64> {
    let part = text.get(range)?;

    if !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    part.parse().ok()
}

fn skip_fraction(rest: &str) -> Option<&str> {
    let Some(fraction) = rest.strip_prefix('.') else {
        return Some(rest);
    };

    let end = fraction
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(fraction.len());

    (end > 0).then(|| &fraction[end..])
}

fn offset_seconds(zone: &str) -> Option<i64> {
    if zone == "Z" || zone == "z" {
        return Some(0);
    }

    let sign = match zone.as_bytes().first() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => return None,
    };

    if zone.len() != 6 || zone.as_bytes()[3] != b':' {
        return None;
    }

    let hours = digits(zone, 1..3)?;
    let minutes = digits(zone, 4..6)?;

    Some(sign * (hours * 3_600 + minutes * 60))
}

/* Howard Hinnant's days_from_civil */
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_and_offset_forms_parse_to_the_same_second() {
        assert_eq!(unix_seconds("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            unix_seconds("2026-10-24T12:00:00.123Z"),
            Some(1_792_843_200)
        );
        assert_eq!(
            unix_seconds("2026-10-24T14:00:00+02:00"),
            Some(1_792_843_200)
        );
        assert_eq!(unix_seconds("2000-02-29T00:00:00Z"), Some(951_782_400));
    }

    #[test]
    fn malformed_times_are_rejected() {
        for bad in [
            "",
            "2026-10-24",
            "2026-13-24T12:00:00Z",
            "2026-10-24T12:00:00",
            "2026-10-24T12:00:00.Z",
            "2026-10-24T12:00:00+0200",
            "2026-1O-24T12:00:00Z",
        ] {
            assert_eq!(unix_seconds(bad), None, "{bad}");
        }
    }
}
