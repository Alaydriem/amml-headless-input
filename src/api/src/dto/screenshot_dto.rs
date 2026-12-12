use headless_input_core::structs::{ScreenshotLayer, ScreenshotShot};
use serde::{Deserialize, Serialize};

// The text that goes with the image of `screenshot`: the facts about the PNG.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenshotDto {
    // where the instance saved the PNG
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub source_width: u32,
    pub source_height: u32,
    // "mods" or "game"
    pub layers: String,
}

impl From<&ScreenshotShot> for ScreenshotDto {
    fn from(shot: &ScreenshotShot) -> Self {
        let layers = match shot.layer {
            ScreenshotLayer::Game => "game",
            ScreenshotLayer::Mods => "mods",
        };
        Self {
            path: shot.path.display().to_string(),
            width: shot.width,
            height: shot.height,
            source_width: shot.source_width,
            source_height: shot.source_height,
            layers: layers.to_owned(),
        }
    }
}
