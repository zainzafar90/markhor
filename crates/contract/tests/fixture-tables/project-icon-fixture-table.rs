use markhor_contract::project_icon::{ProjectIconChoices, SetProjectIcon};

use super::{FixtureCheck, assert_round_trip};

pub const PROJECT_ICON_TYPED: &[FixtureCheck] = &[
    (
        "project-icon-choices",
        assert_round_trip::<ProjectIconChoices>,
    ),
    ("project-icon-set", assert_round_trip::<SetProjectIcon>),
];
