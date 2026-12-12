use schemars::JsonSchema;
use serde::Deserialize;

// The arguments of `screenshot`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ScreenshotArgs {
    /// "mods" (default) includes mod overlays, "game" leaves them out.
    pub layers: Option<String>,
    /// A wider image is scaled down to this width; default 1280.
    pub max_width: Option<u32>,
}
