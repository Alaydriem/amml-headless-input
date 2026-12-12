//! `status`: the state of the instance with the features of its game build.

use std::sync::Arc;

use amm_client::hub::{HubReply, HubTool};
use headless_input_api::dto::NoArgs;
use headless_input_api::port::HostResolver;
use headless_input_api::tools::{StatusTool, ToolContext};
use headless_input_core::structs::Capabilities;

use crate::support::{FakePort, FakeSetup};

#[test]
fn status_includes_features() {
    let features = Capabilities { join_world: false, command: false, ..Capabilities::all() };
    let port = Arc::new(FakePort::new(FakeSetup { features, ..FakeSetup::default() }));
    let tool = StatusTool::new(ToolContext::new(port, HostResolver::new_shared()));

    let HubReply::Json(status) = tool.call(NoArgs {}).unwrap() else { panic!("not a JSON reply") };

    assert_eq!(status.state, "idle");
    assert_eq!(status.screen, "in_world");
    assert!(status.features.join && status.features.leave);
    assert!(!status.features.join_world && !status.features.command);
}
