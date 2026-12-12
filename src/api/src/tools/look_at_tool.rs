use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LiveActionDto, TurnArgs};
use crate::port::HeadlessPort;

pub struct LookAtTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> LookAtTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for LookAtTool<P> {
    type Args = TurnArgs;
    type Reply = Value;
    const NAME: &'static str = "look_at";
    const DESCRIPTION: &'static str = "Turn to face yaw and pitch degrees over a duration.";

    fn call(&self, args: TurnArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::LookAt { yaw: args.yaw, pitch: args.pitch, over: args.over })
    }
}
