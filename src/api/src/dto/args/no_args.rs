use schemars::JsonSchema;
use serde::Deserialize;

// The arguments of `stop`, `status`, `list_worlds` and `release`: none. The schema names an empty `properties`
// object, which the hub needs to offer the tool.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[schemars(extend("properties" = {}))]
pub struct NoArgs {}
