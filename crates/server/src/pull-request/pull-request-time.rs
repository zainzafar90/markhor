use markhor_contract::unix_time::unix_millis;

/* UTC "Z" stamps only, whole seconds */
pub fn parse_iso(text: &str) -> Option<i64> {
    if !text.ends_with('Z') {
        return None;
    }

    unix_millis(text).map(|millis| millis.div_euclid(1_000))
}

pub fn duration_ms(start: &str, end: &str) -> Option<u64> {
    let seconds = parse_iso(end)? - parse_iso(start)?;

    u64::try_from(seconds).ok().map(|seconds| seconds * 1_000)
}

#[cfg(test)]
mod tests {
    use markhor_contract::usage_limits::rfc3339_from_unix;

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
    fn the_contract_formatter_reads_back_what_parse_read() {
        for epoch in [0, 1_793_006_100, 951_782_400, 4_102_444_800] {
            assert_eq!(parse_iso(&rfc3339_from_unix(epoch).unwrap()), Some(epoch));
        }
    }

    #[test]
    fn duration_is_end_minus_start_and_null_when_it_cannot_be_told() {
        let start = "2026-10-26T09:00:00Z";

        assert_eq!(duration_ms(start, "2026-10-26T09:01:31Z"), Some(91_000));
        assert_eq!(duration_ms(start, "2026-10-26T08:59:00Z"), None);
        assert_eq!(duration_ms(start, ""), None);
    }
}
