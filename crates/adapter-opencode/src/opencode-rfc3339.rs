pub fn epoch_millis(stamp: &str) -> Option<i64> {
    let (date, rest) = stamp.split_once(['T', 't', ' '])?;
    let zone_at = rest.find(['Z', 'z', '+', '-'])?;
    let (clock, zone) = rest.split_at(zone_at);
    let (hms, fraction) = clock.split_once('.').unwrap_or((clock, "000"));

    let [year, month, day] = fields(date, '-', [4, 2, 2])?;
    let [hour, minute, second] = fields(hms, ':', [2, 2, 2])?;

    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second <= 60;

    if !valid {
        return None;
    }

    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second;

    Some((seconds - offset_seconds(zone)?) * 1_000 + millis(fraction)?)
}

fn fields(text: &str, separator: char, widths: [usize; 3]) -> Option<[i64; 3]> {
    let mut parts = text.split(separator);
    let mut values = [0; 3];

    for (value, width) in values.iter_mut().zip(widths) {
        *value = number(parts.next()?, width)?;
    }

    parts.next().is_none().then_some(values)
}

fn number(text: &str, width: usize) -> Option<i64> {
    let digits = text.len() == width && text.bytes().all(|byte| byte.is_ascii_digit());

    digits.then(|| text.parse().ok()).flatten()
}

fn millis(fraction: &str) -> Option<i64> {
    if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    let padded = format!("{fraction:0<3}");

    padded[..3].parse().ok()
}

fn offset_seconds(zone: &str) -> Option<i64> {
    if zone.eq_ignore_ascii_case("z") {
        return Some(0);
    }

    let sign = match zone.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let (hours, minutes) = zone[1..].split_once(':')?;
    let hours = number(hours, 2)?;
    let minutes = number(minutes, 2)?;

    (hours < 24 && minutes < 60).then_some(sign * (hours * 3_600 + minutes * 60))
}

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
    use super::epoch_millis;

    #[test]
    fn reads_the_server_format_and_offsets() {
        assert_eq!(epoch_millis("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            epoch_millis("2026-10-24T12:34:56.789Z"),
            Some(1_792_845_296_789)
        );
        assert_eq!(
            epoch_millis("2026-10-24T14:34:56.7+02:00"),
            Some(1_792_845_296_700)
        );
        assert_eq!(
            epoch_millis("2024-02-29t00:00:00-00:30"),
            Some(1_709_166_600_000)
        );
    }

    #[test]
    fn rejects_malformed_stamps() {
        for stamp in [
            "",
            "2026-10-24",
            "2026-10-24T12:34:56",
            "2026-13-24T12:34:56Z",
            "2026-10-24T12:34:56.Z",
            "2026-10-24T24:00:00Z",
            "2026-10-24T12:34Z",
            "2026-10-24T12:34:56+0200",
            "26-10-24T12:34:56Z",
        ] {
            assert_eq!(epoch_millis(stamp), None, "{stamp}");
        }
    }
}
