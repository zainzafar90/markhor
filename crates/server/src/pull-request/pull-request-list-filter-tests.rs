use markhor_contract::pull_request_list::{PrListFilter, PrListState};

use super::*;

#[test]
fn the_default_filter_lists_open_pull_requests_with_no_search() {
    assert_eq!(gh_args(&PrListFilter::default()), ["--state=open"]);
}

#[test]
fn every_filter_rides_one_call_as_joined_flags() {
    let filter = PrListFilter {
        state: PrListState::Merged,
        mine: true,
        review_requested: true,
        draft: true,
        label: Some("-odd".to_owned()),
    };

    assert_eq!(
        gh_args(&filter),
        [
            "--state=merged",
            "--author=@me",
            "--search=review-requested:@me",
            "--draft",
            "--label=-odd"
        ]
    );
}

#[test]
fn a_label_filter_is_bounded_and_plain() {
    let long = "x".repeat(51);

    for label in ["", "a,b", "a\nb", long.as_str()] {
        let filter = PrListFilter {
            label: Some(label.to_owned()),
            ..PrListFilter::default()
        };

        assert!(check_filter(&filter).is_err(), "{label:?}");
    }
}

#[test]
fn distinct_filters_get_distinct_cache_keys() {
    let mine = PrListFilter {
        mine: true,
        ..PrListFilter::default()
    };

    assert_ne!(cache_key(&mine), cache_key(&PrListFilter::default()));
}
