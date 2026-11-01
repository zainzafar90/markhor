use crate::ffi::ffi_records_usage::{UsageIsland, UsageLimit};

fn named(limit: &UsageLimit, id: &str, name: Option<&str>) -> UsageLimit {
    let Some(name) = name else {
        return limit.clone();
    };

    UsageLimit {
        key: format!("{id}:{}", limit.key),
        label: format!("{name} {}", limit.label),
        ..limit.clone()
    }
}

/* (server id, name, island); fullest primary leads */
pub fn merge_usage(islands: &[(String, Option<String>, UsageIsland)]) -> Option<UsageIsland> {
    let leader = islands
        .iter()
        .enumerate()
        .fold(None, |best, (index, each)| match best {
            Some((_, percent)) if each.2.primary.percent <= percent => best,
            _ => Some((index, each.2.primary.percent)),
        })?;
    let (id, name, island) = &islands[leader.0];
    let mut others: Vec<UsageLimit> = island
        .others
        .iter()
        .map(|limit| named(limit, id, name.as_deref()))
        .collect();

    for (index, (id, name, each)) in islands.iter().enumerate() {
        if index == leader.0 {
            continue;
        }

        others.push(named(&each.primary, id, name.as_deref()));
        others.extend(
            each.others
                .iter()
                .map(|limit| named(limit, id, name.as_deref())),
        );
    }

    Some(UsageIsland {
        primary: named(&island.primary, id, name.as_deref()),
        others,
        observed_at_ms: islands.iter().map(|each| each.2.observed_at_ms).max()?,
    })
}
