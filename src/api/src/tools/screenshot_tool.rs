use amm_client::hub::{HubError, HubReply, HubTool};
use headless_input_core::structs::ScreenshotRequest;

use super::{PortFailure, ToolContext};
use crate::dto::{ScreenshotArgs, ScreenshotDto};
use crate::port::{HeadlessPort, PortError};

// The `screenshot` tool. The PNG is the image of the reply and the facts about it are its text.
pub struct ScreenshotTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> ScreenshotTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for ScreenshotTool<P> {
    type Args = ScreenshotArgs;
    type Reply = ScreenshotDto;
    const NAME: &'static str = "screenshot";
    const DESCRIPTION: &'static str = "An image of the game as the player sees it, from any screen. layers: \"mods\" (default) includes mod overlays, \"game\" leaves them out. max_width (default 1280) scales a wider image down.";

    fn call(&self, args: ScreenshotArgs) -> Result<HubReply<ScreenshotDto>, HubError> {
        let request = ScreenshotRequest::parse(args.layers.as_deref(), args.max_width)
            .map_err(|why| PortFailure::hub(PortError::Bad(why)))?;
        let shot = self.context.port().screenshot(request).map_err(PortFailure::hub)?;
        let text = serde_json::to_string(&ScreenshotDto::from(&shot))
            .map_err(|error| HubError::internal(error.to_string()))?;
        Ok(HubReply::Image { png: shot.png, text: Some(text) })
    }
}
