use super::{MASKED, SecretMask};

impl SecretMask {
    /* whole text, plus secret starts reaching a cut */
    pub fn clipped_at(&self, text: &str, cuts: &[usize]) -> String {
        if self.is_empty() {
            return text.to_owned();
        }

        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut at = 0;

        while at < bytes.len() {
            match self.hidden_len(bytes, at, cuts) {
                Some(len) => {
                    out.extend_from_slice(MASKED);
                    at += len;
                }
                None => {
                    out.push(bytes[at]);
                    at += 1;
                }
            }
        }

        String::from_utf8_lossy(&out).into_owned()
    }

    fn hidden_len(&self, bytes: &[u8], at: usize, cuts: &[usize]) -> Option<usize> {
        let full = self.full_at(&bytes[at..]);
        let pending = cuts
            .iter()
            .copied()
            .filter(|cut| *cut > at && *cut <= bytes.len())
            .min()
            .filter(|cut| self.starts_one(&bytes[at..*cut]));

        match (full, pending) {
            (Some(len), Some(cut)) if at + len <= cut => Some(cut - at),
            (Some(len), _) => Some(len),
            (None, pending) => pending.map(|cut| cut - at),
        }
    }
}
