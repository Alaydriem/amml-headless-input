use schemars::JsonSchema;
use serde::Deserialize;

// The arguments of `scroll`: the wheel steps.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ScrollArgs {
    /// Wheel steps; positive scrolls up.
    pub steps: i32,
}
