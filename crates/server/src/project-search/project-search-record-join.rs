const NAME_CAP: usize = 4096;

/* a file name holding a newline arrives as several lines */
#[derive(Debug, Default)]
pub struct NameJoiner {
    name: Vec<u8>,
}

impl NameJoiner {
    /* a line without NUL starts a name; the first line with NUL ends it */
    pub fn push(&mut self, line: &[u8]) -> Option<Vec<u8>> {
        if !line.contains(&0) {
            self.name.extend_from_slice(line);
            self.name.push(b'\n');

            if self.name.len() > NAME_CAP {
                self.name.clear();
            }

            return None;
        }

        let mut whole = std::mem::take(&mut self.name);

        whole.extend_from_slice(line);

        Some(whole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_search::parse::parse_record;

    #[test]
    fn a_record_in_one_line_passes_through() {
        let mut join = NameJoiner::default();

        assert_eq!(
            join.push(b"a.txt\x001\x001\x00hit"),
            Some(b"a.txt\x001\x001\x00hit".to_vec())
        );
    }

    #[test]
    fn the_lines_of_a_name_with_a_newline_join_into_one_record() {
        let mut join = NameJoiner::default();

        assert_eq!(join.push(b"actual"), None);

        let whole = join.push(b"other.txt\x007\x002\x00hit").unwrap();
        let record = parse_record(&whole).unwrap();

        assert_eq!(record.path, "actual\nother.txt");
        assert_eq!((record.line, record.column), (7, 2));
        assert!(
            join.push(b"next.txt\x001\x001\x00x")
                .is_some_and(|raw| raw.starts_with(b"next.txt"))
        );
    }

    #[test]
    fn a_name_that_never_ends_is_dropped_not_kept_growing() {
        let mut join = NameJoiner::default();

        for _ in 0..NAME_CAP {
            join.push(b"xx");
        }

        assert!(join.name.len() <= NAME_CAP);
    }
}
