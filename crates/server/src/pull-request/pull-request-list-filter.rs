use markhor_contract::pull_request_list::{PrListFilter, PrListState};

use crate::op_error::OpError;

pub const LABEL_CAP: usize = 50;

pub fn check_filter(filter: &PrListFilter) -> Result<(), OpError> {
    if let Some(label) = &filter.label {
        let bad = label.trim().is_empty()
            || label.chars().count() > LABEL_CAP
            || label.contains(',')
            || label.chars().any(char::is_control);

        if bad {
            return Err(OpError::invalid("the label filter is not a valid label"));
        }
    }

    Ok(())
}

/* `=` joins keep values from reading as flags */
pub fn gh_args(filter: &PrListFilter) -> Vec<String> {
    let state = match filter.state {
        PrListState::Open => "open",
        PrListState::Closed => "closed",
        PrListState::Merged => "merged",
    };
    let mut args = vec![format!("--state={state}")];

    if filter.mine {
        args.push("--author=@me".to_owned());
    }

    if filter.review_requested {
        args.push("--search=review-requested:@me".to_owned());
    }

    if filter.draft {
        args.push("--draft".to_owned());
    }

    if let Some(label) = &filter.label {
        args.push(format!("--label={label}"));
    }

    args
}

/* one cache slot per distinct filter */
pub fn cache_key(filter: &PrListFilter) -> String {
    gh_args(filter).join("\u{1f}")
}

#[cfg(test)]
#[path = "pull-request-list-filter-tests.rs"]
mod tests;
