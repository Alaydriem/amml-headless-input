use amm_client::hub::{HubError, HubReply, HubTool};
use serde_json::Value;

use super::ToolContext;
use crate::dto::{LiveActionDto, PressArgs};
use crate::port::HeadlessPort;

pub struct PressTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> PressTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }
}

impl<P: HeadlessPort> HubTool for PressTool<P> {
    type Args = PressArgs;
    type Reply = Value;
    const NAME: &'static str = "press";
    const DESCRIPTION: &'static str = "Press and release one key by name, such as E (inventory), Esc (close a screen) or F5 (camera). Esc with no screen open opens the pause menu. Movement, jump, sneak, sprint and hotbar keys have their own tools.";

    fn call(&self, args: PressArgs) -> Result<HubReply<Value>, HubError> {
        self.context.live(LiveActionDto::Press { key: args.key })
    }
}
