const BASE_DELAY_MS: u64 = 1_000;
const MAX_DELAY_MS: u64 = 30_000;

/* 1, 2, 4 … capped at 30 s */
pub fn backoff_delay_ms(attempt: u32) -> u64 {
    BASE_DELAY_MS
        .saturating_mul(1u64 << attempt.min(16))
        .min(MAX_DELAY_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_from_one_second_and_stops_at_thirty() {
        let delays: Vec<_> = (0..7).map(backoff_delay_ms).collect();

        assert_eq!(delays, [1_000, 2_000, 4_000, 8_000, 16_000, 30_000, 30_000]);
        assert_eq!(backoff_delay_ms(u32::MAX), 30_000);
    }
}
