use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LiveActionDto, MoveArgs};
use crate::port::HeadlessPort;

pub struct MoveTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> MoveTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for MoveTool<P> {
    type Args = MoveArgs;
    type Reply = Value;
    const NAME: &'static str = "move";
    const DESCRIPTION: &'static str =
        "Hold movement keys (forward, back, left, right) for a duration, or until the live session ends.";

    fn call(&self, args: MoveArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Hold { keys: args.hold, for_time: args.for_time })
    }
}
