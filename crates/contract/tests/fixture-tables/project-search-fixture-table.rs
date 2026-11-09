use markhor_contract::project_search::{ProjectSearchResults, ProjectSearchWarm};

use super::{FixtureCheck, assert_round_trip};

pub const PROJECT_SEARCH_TYPED: &[FixtureCheck] = &[
    (
        "project-search-results",
        assert_round_trip::<ProjectSearchResults>,
    ),
    (
        "project-search-results-reference",
        assert_round_trip::<ProjectSearchResults>,
    ),
    (
        "project-search-warm",
        assert_round_trip::<ProjectSearchWarm>,
    ),
];
