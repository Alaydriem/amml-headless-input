use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{HotbarArgs, LiveActionDto};
use crate::port::HeadlessPort;

pub struct HotbarTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> HotbarTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for HotbarTool<P> {
    type Args = HotbarArgs;
    type Reply = Value;
    const NAME: &'static str = "hotbar";
    const DESCRIPTION: &'static str = "Select a hotbar slot, 1 to 9.";

    fn call(&self, args: HotbarArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Hotbar { slot: args.slot })
    }
}
