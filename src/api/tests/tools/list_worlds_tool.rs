//! `list_worlds`: the worlds of this instance in the order `join_world` searches them.

use std::sync::Arc;

use amm_client::hub::{HubReply, HubTool};
use headless_input_api::dto::NoArgs;
use headless_input_api::port::HostResolver;
use headless_input_api::tools::{ListWorldsTool, ToolContext};
use headless_input_core::structs::{WorldEntry, WorldStorage};

use crate::support::{FakePort, FakeSetup};

#[test]
fn list_worlds_gives_each_world_of_the_instance() {
    let world = WorldEntry {
        level_id: "id1".to_owned(),
        name: "Test Flat".to_owned(),
        storage: WorldStorage::User,
        owner: "owner".to_owned(),
        last_played: Some(0),
    };
    let port = Arc::new(FakePort::new(FakeSetup { worlds: vec![world], ..FakeSetup::default() }));
    let tool = ListWorldsTool::new(ToolContext::new(port, HostResolver::new_shared()));

    let HubReply::Json(worlds) = tool.call(NoArgs {}).unwrap() else { panic!("not a JSON reply") };

    assert_eq!(worlds.len(), 1);
    assert_eq!(worlds[0].name, "Test Flat");
    assert_eq!(worlds[0].level_id, "id1");
    assert_eq!(worlds[0].storage, "user");
    assert_eq!(worlds[0].last_played.as_deref(), Some("1970-01-01T00:00:00Z"));
}
