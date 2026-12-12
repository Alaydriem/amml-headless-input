use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LiveActionDto, PointerArgs};
use crate::port::HeadlessPort;

pub struct UseTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> UseTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for UseTool<P> {
    type Args = PointerArgs;
    type Reply = Value;
    const NAME: &'static str = "use";
    const DESCRIPTION: &'static str = "Use: one click, or hold for a duration.";

    fn call(&self, args: PointerArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Pointer { action: "use".to_owned(), hold: args.hold })
    }
}
