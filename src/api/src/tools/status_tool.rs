use amm_client::hub::{HubError, HubReply, HubTool};

use super::ToolContext;
use crate::dto::{NoArgs, StatusDto};
use crate::port::HeadlessPort;

pub struct StatusTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> StatusTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for StatusTool<P> {
    type Args = NoArgs;
    type Reply = StatusDto;
    const NAME: &'static str = "status";
    const DESCRIPTION: &'static str = "Whether a run or live session is active, the current step and repeat passes, ticks elapsed, the last result, position, yaw, pitch and dimension, and the features the game build of the instance gives.";

    fn call(&self, _args: NoArgs) -> Result<HubReply<StatusDto>, HubError> {
        let port = self.context.port();
        Ok(HubReply::Json(StatusDto::new(&port.status(), port.features())))
    }
}
