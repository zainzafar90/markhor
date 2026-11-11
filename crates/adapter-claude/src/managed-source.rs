use crate::configured_model::ModelOnly;

const CONTROL_KEY: &str = "wslInheritsWindowsSettings";

pub(crate) struct Selection {
    /* every admin source, highest first */
    pub(crate) admin: Vec<ModelOnly>,
    applied: Vec<bool>,
    group_of: Vec<usize>,
}

impl Selection {
    /* sources Claude applies for ordinary keys */
    pub(crate) fn active(&self) -> impl Iterator<Item = &ModelOnly> {
        self.admin
            .iter()
            .zip(&self.applied)
            .filter_map(|(doc, applied)| applied.then_some(doc))
    }

    /* top applied source with a list owns it; sources never merge */
    pub(crate) fn available_models(&self) -> Option<Vec<String>> {
        let owner = self
            .active_indexed()
            .find(|(_, doc)| doc.available.is_some())
            .map(|(index, _)| self.group_of[index])?;

        Some(
            self.active_indexed()
                .filter(|(index, _)| self.group_of[*index] == owner)
                .filter_map(|(_, doc)| doc.available.as_ref())
                .flatten()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect(),
        )
    }

    fn active_indexed(&self) -> impl Iterator<Item = (usize, &ModelOnly)> {
        self.admin
            .iter()
            .enumerate()
            .filter(|(index, _)| self.applied[*index])
    }
}

fn has_policy_key(doc: &ModelOnly) -> bool {
    doc.model.is_some()
        || doc.thinking.is_some()
        || doc.env.is_some()
        || doc.available.is_some()
        || doc
            .others
            .iter()
            .any(|(key, value)| value.is_some() && key != CONTROL_KEY)
}

/* groups arrive highest priority first */
pub(crate) fn select(groups: impl Iterator<Item = Vec<ModelOnly>>) -> Selection {
    let groups: Vec<Vec<ModelOnly>> = groups.collect();
    let present = |group: &Vec<ModelOnly>| group.iter().any(has_policy_key);
    let merge = groups
        .iter()
        .find(|group| present(group) || group.iter().any(|doc| doc.behavior.is_some()))
        .and_then(|group| group.iter().find_map(|doc| doc.behavior.as_deref()))
        == Some("merge");
    let mut admin = Vec::new();
    let mut applied = Vec::new();
    let mut group_of = Vec::new();
    let mut chosen = false;

    for (index, group) in groups.into_iter().enumerate() {
        let take = present(&group) && (merge || !chosen);

        chosen |= present(&group);
        applied.extend(group.iter().map(|_| take));
        group_of.extend(group.iter().map(|_| index));
        admin.extend(group);
    }

    Selection {
        admin,
        applied,
        group_of,
    }
}
