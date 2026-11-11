use super::with_json_forms;

const CUT_MARKS: [&str; 4] = ["…", "\n… [truncated]", "\n[output cut]", "…\n"];

/* a secret form, or a form start before a cut */
pub(crate) fn leak(shown: &str, secrets: &[String], shape: fn(&str) -> String) -> Option<String> {
    let forms: Vec<String> = with_json_forms(&with_json_forms(secrets))
        .iter()
        .map(|form| shape(form))
        .collect();
    let marks: Vec<(usize, usize)> = CUT_MARKS
        .iter()
        .map(|mark| shape(mark))
        .flat_map(|mark| {
            let found: Vec<usize> = shown.match_indices(&mark).map(|(at, _)| at).collect();

            found.into_iter().map(move |at| (at, at + mark.len()))
        })
        .collect();
    let inside = |at: usize| marks.iter().any(|&(start, end)| start < at && at < end);
    let cuts = marks.iter().map(|&(at, _)| at).filter(|&at| !inside(at));

    for cut in cuts {
        let starts = shown[..cut].char_indices().map(|(at, _)| at);

        for start in starts.filter(|&at| at + 64 > cut) {
            let before = &shown[start..cut];

            if forms.iter().any(|form| form.starts_with(before)) {
                return Some(before.to_owned());
            }
        }
    }

    forms.into_iter().find(|form| shown.contains(form.as_str()))
}
