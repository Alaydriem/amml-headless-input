use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{KeyArgs, LiveActionDto};
use crate::port::HeadlessPort;

pub struct JumpTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> JumpTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for JumpTool<P> {
    type Args = KeyArgs;
    type Reply = Value;
    const NAME: &'static str = "jump";
    const DESCRIPTION: &'static str = "Hold jump for a duration, or until the live session ends.";

    fn call(&self, args: KeyArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Hold { keys: vec!["jump".to_owned()], for_time: args.for_time })
    }
}
