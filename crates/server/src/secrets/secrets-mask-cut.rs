use super::{MASKED, SecretMask};

impl SecretMask {
    /* whole text, plus secret starts reaching a cut */
    pub fn clipped_at(&self, text: &str, cuts: &[usize]) -> String {
        let mut stream = Self {
            min_hold: 1,
            ..self.fresh()
        };
        let mut out = stream.push_cut_text(text, cuts);

        out.push_str(&stream.finish_text());

        out
    }

    /* push, masking held starts at each sorted cut */
    pub fn push_cut_text(&mut self, text: &str, cuts: &[usize]) -> String {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut from = 0;

        for &cut in cuts {
            if cut < from || cut > bytes.len() {
                continue;
            }

            out.extend(self.push(&bytes[from..cut]));
            out.extend_from_slice(self.cut());
            from = cut;
        }

        out.extend(self.push(&bytes[from..]));

        String::from_utf8_lossy(&out).into_owned()
    }

    fn cut(&mut self) -> &'static [u8] {
        let held = self.window.len() > self.sent;

        self.window.clear();
        self.sent = 0;

        match held {
            true => MASKED,
            false => b"",
        }
    }
}
