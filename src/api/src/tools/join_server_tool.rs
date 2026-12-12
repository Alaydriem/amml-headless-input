use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{JoinServerArgs, LiveActionDto};
use crate::port::HeadlessPort;

pub struct JoinServerTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> JoinServerTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for JoinServerTool<P> {
    type Args = JoinServerArgs;
    type Reply = Value;
    const NAME: &'static str = "join_server";
    const DESCRIPTION: &'static str =
        "Join a server by address and port (default 19132); leaves the current world first.";

    fn call(&self, args: JoinServerArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::JoinServer {
            address: args.address,
            port: args.port.unwrap_or(JoinServerArgs::DEFAULT_PORT),
            timeout: args.timeout,
        })
    }
}
