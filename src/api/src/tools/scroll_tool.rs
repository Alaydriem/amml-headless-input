use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LiveActionDto, ScrollArgs};
use crate::port::HeadlessPort;

pub struct ScrollTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> ScrollTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for ScrollTool<P> {
    type Args = ScrollArgs;
    type Reply = Value;
    const NAME: &'static str = "scroll";
    const DESCRIPTION: &'static str = "Scroll the mouse wheel by steps; positive scrolls up.";

    fn call(&self, args: ScrollArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Scroll { steps: args.steps })
    }
}
