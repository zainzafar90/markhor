/* quieter than this reads as silence */
const FLOOR_DB: f32 = -50.0;

/* 0 is silence, 1 is full scale */
pub fn level_of(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }

    let energy: f32 = samples.iter().map(|sample| sample * sample).sum();
    let rms = (energy / samples.len() as f32).sqrt();

    if rms <= 0.0 {
        return 0.0;
    }

    ((20.0 * rms.log10() - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_and_no_samples_read_as_zero() {
        assert_eq!(level_of(&[]), 0.0);
        assert_eq!(level_of(&[0.0; 64]), 0.0);
    }

    #[test]
    fn full_scale_reads_as_one() {
        assert!((level_of(&[1.0, -1.0, 1.0, -1.0]) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_quiet_voice_sits_between() {
        let level = level_of(&[0.05, -0.05, 0.05, -0.05]);

        assert!(level > 0.4 && level < 0.8, "level was {level}");
    }

    #[test]
    fn noise_below_the_floor_is_clamped_to_zero() {
        assert_eq!(level_of(&[0.000_001; 16]), 0.0);
    }

    #[test]
    fn louder_never_reads_lower() {
        assert!(level_of(&[0.2; 8]) > level_of(&[0.1; 8]));
    }
}
