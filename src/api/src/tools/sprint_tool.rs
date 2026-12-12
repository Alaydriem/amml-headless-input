use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{KeyArgs, LiveActionDto};
use crate::port::HeadlessPort;

pub struct SprintTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> SprintTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for SprintTool<P> {
    type Args = KeyArgs;
    type Reply = Value;
    const NAME: &'static str = "sprint";
    const DESCRIPTION: &'static str = "Hold sprint for a duration, or until the live session ends.";

    fn call(&self, args: KeyArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Hold { keys: vec!["sprint".to_owned()], for_time: args.for_time })
    }
}
