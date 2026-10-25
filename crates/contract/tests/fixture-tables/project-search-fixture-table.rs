use zenro_contract::project_search::ProjectSearchResults;

use super::{FixtureCheck, assert_round_trip};

pub const PROJECT_SEARCH_TYPED: &[FixtureCheck] = &[(
    "project-search-results",
    assert_round_trip::<ProjectSearchResults>,
)];
