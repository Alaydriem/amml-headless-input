use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LiveActionDto, NoArgs};
use crate::port::HeadlessPort;

pub struct ReleaseTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> ReleaseTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for ReleaseTool<P> {
    type Args = NoArgs;
    type Reply = Value;
    const NAME: &'static str = "release";
    const DESCRIPTION: &'static str = "End the live session and release every held input.";

    fn call(&self, _args: NoArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Release)
    }
}
