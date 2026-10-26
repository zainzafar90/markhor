/* RFC 3339 to unix milliseconds; None when malformed */
pub fn unix_millis(text: &str) -> Option<i64> {
    let (date, rest) = text.split_once(['T', 't'])?;
    let zone_at = rest.find(['Z', 'z', '+', '-'])?;
    let (clock, zone) = rest.split_at(zone_at);
    let (hms, fraction) = clock.split_once('.').unwrap_or((clock, ""));

    let [year, month, day] = fields(date, '-')?;
    let [hour, minute, second] = fields(hms, ':')?;

    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second <= 60;

    if !valid {
        return None;
    }

    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second
        - zone_offset_seconds(zone)?;

    Some(seconds * 1_000 + fraction_millis(fraction)?)
}

fn fields(text: &str, separator: char) -> Option<[i64; 3]> {
    let mut parts = text.split(separator).map(digits);

    let fields = [parts.next()??, parts.next()??, parts.next()??];

    parts.next().is_none().then_some(fields)
}

fn digits(text: &str) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    text.parse().ok()
}

fn fraction_millis(fraction: &str) -> Option<i64> {
    if fraction.is_empty() {
        return Some(0);
    }

    let millis: String = fraction.chars().chain("00".chars()).take(3).collect();

    digits(fraction).and(digits(&millis))
}

fn zone_offset_seconds(zone: &str) -> Option<i64> {
    if zone.eq_ignore_ascii_case("z") {
        return Some(0);
    }

    let (sign, offset) = match zone.split_at_checked(1)? {
        ("+", offset) => (1, offset),
        ("-", offset) => (-1, offset),
        _ => return None,
    };

    let (hours, minutes) = offset.split_once(':')?;
    let (hours, minutes) = (digits(hours)?, digits(minutes)?);

    (hours < 24 && minutes < 60).then_some(sign * (hours * 3_600 + minutes * 60))
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::unix_millis;

    #[test]
    fn parses_utc_offsets_and_fractions() {
        assert_eq!(unix_millis("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(unix_millis("2000-01-01T00:00:00Z"), Some(946_684_800_000));
        assert_eq!(unix_millis("2000-03-01T00:00:00.5Z"), Some(951_868_800_500));
        assert_eq!(
            unix_millis("2026-10-24T12:00:00.250+02:00"),
            unix_millis("2026-10-24T10:00:00.250Z")
        );
        assert_eq!(
            unix_millis("2026-10-24T10:00:00.123456Z"),
            unix_millis("2026-10-24T10:00:00.123Z")
        );
    }

    #[test]
    fn rejects_malformed_times() {
        for bad in [
            "",
            "2026-10-24",
            "2026-10-24T10:00:00",
            "2026-13-01T00:00:00Z",
            "2026-10-24T10:00:+0Z",
            "2026-10-24T10:00:00.xZ",
            "2026-10-24T10:00:00+0200",
        ] {
            assert_eq!(unix_millis(bad), None, "{bad}");
        }
    }
}
