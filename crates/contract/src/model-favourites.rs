use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::EnvironmentId;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelFavourite {
    pub harness: Harness,
    pub model: String,
}

/* desired state, so two clients never cancel */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetModelFavourite {
    pub harness: Harness,
    pub model: String,
    pub favourite: bool,
}

/* oldest first */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelFavourites {
    pub environment_id: EnvironmentId,
    pub favourites: Vec<ModelFavourite>,
}
