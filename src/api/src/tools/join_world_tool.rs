use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{JoinWorldArgs, LiveActionDto};
use crate::port::HeadlessPort;

pub struct JoinWorldTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> JoinWorldTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for JoinWorldTool<P> {
    type Args = JoinWorldArgs;
    type Reply = Value;
    const NAME: &'static str = "join_world";
    const DESCRIPTION: &'static str = "Open a local world by its name or folder id; leaves the current world first. A name matches without case; the first match wins.";

    fn call(&self, args: JoinWorldArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::JoinWorld { world: args.world, timeout: args.timeout })
    }
}
