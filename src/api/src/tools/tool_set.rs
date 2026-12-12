use std::sync::Arc;

use amm_client::hub::{HubRegistrar, HubSdkError};

use super::{
    AttackTool, HotbarTool, JoinServerTool, JoinWorldTool, JumpTool, LeaveWorldTool, ListWorldsTool, LookAtTool,
    MoveTool, PressTool, ReleaseTool, RunControlFileTool, ScreenshotTool, ScrollTool, SneakTool, SprintTool,
    StatusTool, StopTool, ToolContext, TurnTool, UseTool,
};
use crate::port::{HeadlessPort, HostResolver};

// Every tool of one instance, ready to register with the hub.
pub struct ToolSet<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> ToolSet<P> {
    // how many tools `register` gives the hub
    pub const COUNT: usize = 20;

    pub fn new(port: Arc<P>, resolver: Arc<HostResolver>) -> Self {
        Self { context: ToolContext::new(port, resolver) }
    }

    // registers all tools; the first the hub refuses ends it
    pub fn register(&self, registrar: &HubRegistrar) -> Result<(), HubSdkError> {
        let context = || self.context.clone();
        registrar.tool(Arc::new(RunControlFileTool::new(context())))?;
        registrar.tool(Arc::new(StopTool::new(context())))?;
        registrar.tool(Arc::new(StatusTool::new(context())))?;
        registrar.tool(Arc::new(MoveTool::new(context())))?;
        registrar.tool(Arc::new(JumpTool::new(context())))?;
        registrar.tool(Arc::new(SneakTool::new(context())))?;
        registrar.tool(Arc::new(SprintTool::new(context())))?;
        registrar.tool(Arc::new(TurnTool::new(context())))?;
        registrar.tool(Arc::new(LookAtTool::new(context())))?;
        registrar.tool(Arc::new(AttackTool::new(context())))?;
        registrar.tool(Arc::new(UseTool::new(context())))?;
        registrar.tool(Arc::new(HotbarTool::new(context())))?;
        registrar.tool(Arc::new(PressTool::new(context())))?;
        registrar.tool(Arc::new(ScrollTool::new(context())))?;
        registrar.tool(Arc::new(JoinServerTool::new(context())))?;
        registrar.tool(Arc::new(JoinWorldTool::new(context())))?;
        registrar.tool(Arc::new(ListWorldsTool::new(context())))?;
        registrar.tool(Arc::new(ScreenshotTool::new(context())))?;
        registrar.tool(Arc::new(LeaveWorldTool::new(context())))?;
        registrar.tool(Arc::new(ReleaseTool::new(context())))?;
        Ok(())
    }
}
