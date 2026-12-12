use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::NoArgs;
use crate::port::HeadlessPort;

pub struct StopTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> StopTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for StopTool<P> {
    type Args = NoArgs;
    type Reply = Value;
    const NAME: &'static str = "stop";
    const DESCRIPTION: &'static str = "End the active run or live session.";

    fn call(&self, _args: NoArgs) -> Result<HubReply<Value>, HubError> {
        self.context.stop()
    }
}
