use amm_client::hub::{HubError, HubReply, HubTool};

use super::{PortFailure, ToolContext};
use crate::dto::{NoArgs, WorldDto};
use crate::port::HeadlessPort;

pub struct ListWorldsTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> ListWorldsTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for ListWorldsTool<P> {
    type Args = NoArgs;
    type Reply = Vec<WorldDto>;
    const NAME: &'static str = "list_worlds";
    const DESCRIPTION: &'static str = "The local worlds of the instance, in the order join_world searches them.";

    fn call(&self, _args: NoArgs) -> Result<HubReply<Vec<WorldDto>>, HubError> {
        let catalog = self.context.port().worlds().map_err(PortFailure::hub)?;
        Ok(HubReply::Json(catalog.entries().iter().map(WorldDto::from).collect()))
    }
}
