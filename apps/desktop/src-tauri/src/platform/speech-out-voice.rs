use std::process::Command;

/* macOS voice speed at 1x; the page asks for 0.8x to 2x */
const BASE_WPM: f32 = 180.0;
const MIN_RATE: f32 = 0.8;
const MAX_RATE: f32 = 2.0;
pub const MAX_TEXT_BYTES: usize = 60_000;

#[derive(Debug, PartialEq, Eq)]
pub enum SpeechError {
    Empty,
    TooLong,
    BadRate,
    NothingPlaying,
    Spawn(String),
    Signal(String),
}

impl SpeechError {
    pub fn message(&self) -> String {
        match self {
            Self::Empty => "There is nothing to read".to_owned(),
            Self::TooLong => "That piece is too long to read at once".to_owned(),
            Self::BadRate => "That reading speed is not allowed".to_owned(),
            Self::NothingPlaying => "Nothing is being read".to_owned(),
            Self::Spawn(reason) => format!("The macOS voice could not start: {reason}"),
            Self::Signal(reason) => format!("The macOS voice did not answer: {reason}"),
        }
    }
}

/* how a reading ended on its own; a stop reports nothing */
#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    Finished,
    Failed(String),
}

pub fn words_per_minute(rate: f32) -> Result<u32, SpeechError> {
    if !rate.is_finite() || !(MIN_RATE..=MAX_RATE).contains(&rate) {
        return Err(SpeechError::BadRate);
    }

    Ok((BASE_WPM * rate).round() as u32)
}

/* the text goes over stdin so it never shows in the process list */
pub fn say_command(wpm: u32) -> Command {
    let mut command = Command::new("/usr/bin/say");

    command.args(["-r", &wpm.to_string(), "-f", "-"]);
    command
}

pub fn check_text(text: &str) -> Result<(), SpeechError> {
    if text.trim().is_empty() {
        return Err(SpeechError::Empty);
    }

    if text.len() > MAX_TEXT_BYTES {
        return Err(SpeechError::TooLong);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_maps_to_words_per_minute_inside_the_page_range() {
        assert_eq!(words_per_minute(1.0), Ok(180));
        assert_eq!(words_per_minute(0.8), Ok(144));
        assert_eq!(words_per_minute(2.0), Ok(360));
    }

    #[test]
    fn a_speed_outside_the_range_or_not_a_number_is_refused() {
        assert_eq!(words_per_minute(0.5), Err(SpeechError::BadRate));
        assert_eq!(words_per_minute(2.5), Err(SpeechError::BadRate));
        assert_eq!(words_per_minute(f32::NAN), Err(SpeechError::BadRate));
        assert_eq!(words_per_minute(f32::INFINITY), Err(SpeechError::BadRate));
    }

    #[test]
    fn the_reply_text_goes_over_stdin_and_never_onto_the_command_line() {
        let command = say_command(180);
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy())
            .collect();

        assert_eq!(command.get_program(), "/usr/bin/say");
        assert_eq!(args, ["-r", "180", "-f", "-"]);
    }

    #[test]
    fn empty_or_huge_text_is_refused() {
        assert_eq!(check_text("  \n"), Err(SpeechError::Empty));
        assert_eq!(
            check_text(&"a".repeat(MAX_TEXT_BYTES + 1)),
            Err(SpeechError::TooLong)
        );
        assert_eq!(check_text("hello"), Ok(()));
    }
}
