use std::path::Path;

use markhor_contract::folder_files::FileWriter;

use super::FileWriters;

#[test]
fn a_matching_save_names_the_host_and_a_changed_file_says_other() {
    let writers = FileWriters::default();
    let nowhere = Path::new("/nonexistent");

    assert_eq!(writers.last(nowhere, "c", "a.txt", "h1"), None);

    writers.record("c", "a.txt", "h1", None);

    assert_eq!(
        writers.last(nowhere, "c", "a.txt", "h1"),
        Some(FileWriter::Device {
            name: "this computer".to_owned()
        })
    );
    assert_eq!(
        writers.last(nowhere, "c", "a.txt", "h2"),
        Some(FileWriter::Other)
    );
}

#[test]
fn the_oldest_record_is_dropped_past_the_cap() {
    let writers = FileWriters::default();
    let nowhere = Path::new("/nonexistent");

    for number in 0..65 {
        writers.record("c", &format!("{number}.txt"), "h", None);
    }

    assert_eq!(writers.last(nowhere, "c", "0.txt", "h"), None);
    assert!(writers.last(nowhere, "c", "64.txt", "h").is_some());
}
