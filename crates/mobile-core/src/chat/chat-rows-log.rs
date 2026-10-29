pub enum Change {
    Insert,
    Update,
    Remove,
}

pub struct Entry {
    pub revision: u64,
    pub key: String,
    pub change: Change,
}

pub fn fold(
    inserted: &mut Vec<String>,
    updated: &mut Vec<String>,
    removed: &mut Vec<String>,
    entry: &Entry,
) {
    let key = &entry.key;

    match entry.change {
        Change::Insert => {
            if !inserted.contains(key) {
                inserted.push(key.clone());
            }
        }
        Change::Update => {
            if !inserted.contains(key) && !updated.contains(key) {
                updated.push(key.clone());
            }
        }
        Change::Remove => {
            updated.retain(|own| own != key);

            if let Some(at) = inserted.iter().position(|own| own == key) {
                inserted.remove(at);
            } else if !removed.contains(key) {
                removed.push(key.clone());
            }
        }
    }
}
