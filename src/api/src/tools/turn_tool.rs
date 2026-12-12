use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LiveActionDto, TurnArgs};
use crate::port::HeadlessPort;

pub struct TurnTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> TurnTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for TurnTool<P> {
    type Args = TurnArgs;
    type Reply = Value;
    const NAME: &'static str = "turn";
    const DESCRIPTION: &'static str = "Turn by yaw and pitch degrees over a duration.";

    fn call(&self, args: TurnArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Turn { yaw: args.yaw, pitch: args.pitch, over: args.over })
    }
}
