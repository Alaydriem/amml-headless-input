use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LeaveWorldArgs, LiveActionDto};
use crate::port::HeadlessPort;

pub struct LeaveWorldTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> LeaveWorldTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for LeaveWorldTool<P> {
    type Args = LeaveWorldArgs;
    type Reply = Value;
    const NAME: &'static str = "leave_world";
    const DESCRIPTION: &'static str = "Leave the current world.";

    fn call(&self, args: LeaveWorldArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::LeaveWorld { timeout: args.timeout })
    }
}
