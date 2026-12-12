use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{KeyArgs, LiveActionDto};
use crate::port::HeadlessPort;

pub struct SneakTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> SneakTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for SneakTool<P> {
    type Args = KeyArgs;
    type Reply = Value;
    const NAME: &'static str = "sneak";
    const DESCRIPTION: &'static str = "Hold sneak for a duration, or until the live session ends.";

    fn call(&self, args: KeyArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Hold { keys: vec!["sneak".to_owned()], for_time: args.for_time })
    }
}
