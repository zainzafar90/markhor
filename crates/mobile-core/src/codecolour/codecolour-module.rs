#[path = "codecolour-diff.rs"]
mod codecolour_diff;
#[path = "codecolour-kind.rs"]
pub mod codecolour_kind;
#[path = "codecolour-lang.rs"]
mod codecolour_lang;
#[path = "codecolour-lang-tables.rs"]
mod codecolour_lang_tables;
#[path = "codecolour-lang-tables-more.rs"]
mod codecolour_lang_tables_more;
#[path = "codecolour-scan.rs"]
mod codecolour_scan;
#[path = "codecolour-spans.rs"]
pub mod codecolour_spans;

#[cfg(test)]
#[path = "codecolour-tests.rs"]
mod tests;
