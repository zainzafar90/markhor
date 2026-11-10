use std::collections::HashMap;

use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_stack::{PrStack, PrStackItem};
use serde::Deserialize;
use serde_json::Value;

use crate::pull_request::text::clean;

const STACKS_KEPT: usize = 50;
const DEPTH_KEPT: usize = 50;

#[derive(Deserialize)]
struct Raw {
    number: u64,
    title: String,
    state: String,
    #[serde(rename = "isDraft")]
    draft: bool,
    #[serde(rename = "headRefName")]
    head: String,
    #[serde(rename = "baseRefName")]
    base: String,
    #[serde(rename = "isCrossRepository", default)]
    cross_repo: bool,
}

pub fn stacks_of(listed: &[Value]) -> Vec<PrStack> {
    let open: Vec<Raw> = listed
        .iter()
        .filter_map(|value| Raw::deserialize(value).ok())
        .filter(|raw| raw.state == "OPEN")
        .collect();

    let parents = parents_of(&open);
    let mut children: HashMap<usize, Vec<usize>> = HashMap::new();

    for (child, parent) in parents.iter().enumerate() {
        if let Some(parent) = parent {
            children.entry(*parent).or_default().push(child);
        }
    }

    /* a cycle has no root */
    let roots = (0..open.len()).filter(|index| parents[*index].is_none());
    let mut stacks = Vec::new();

    for root in roots {
        walk(&open, &children, vec![root], &mut stacks);
    }

    stacks.truncate(STACKS_KEPT);
    stacks
}

/* a head shared by two has no parent */
fn parents_of(open: &[Raw]) -> Vec<Option<usize>> {
    let mut by_head: HashMap<&str, Option<usize>> = HashMap::new();

    for (index, raw) in open.iter().enumerate() {
        if raw.cross_repo {
            continue;
        }

        by_head
            .entry(raw.head.as_str())
            .and_modify(|slot| *slot = None)
            .or_insert(Some(index));
    }

    open.iter()
        .enumerate()
        .map(|(index, raw)| {
            by_head
                .get(raw.base.as_str())
                .copied()
                .flatten()
                .filter(|parent| *parent != index)
        })
        .collect()
}

fn walk(
    open: &[Raw],
    children: &HashMap<usize, Vec<usize>>,
    path: Vec<usize>,
    out: &mut Vec<PrStack>,
) {
    let last = path[path.len() - 1];
    let next = children.get(&last).filter(|_| path.len() < DEPTH_KEPT);

    match next {
        Some(kids) => {
            for kid in kids {
                let mut longer = path.clone();

                longer.push(*kid);
                walk(open, children, longer, out);
            }
        }
        None if path.len() > 1 => out.push(PrStack {
            items: path.iter().map(|index| item_of(&open[*index])).collect(),
        }),
        None => {}
    }
}

fn item_of(raw: &Raw) -> PrStackItem {
    PrStackItem {
        number: raw.number,
        title: clean(&raw.title, 500).0,
        state: if raw.draft {
            PrState::Draft
        } else {
            PrState::Open
        },
    }
}

#[cfg(test)]
#[path = "pull-request-stack-tests.rs"]
mod tests;
