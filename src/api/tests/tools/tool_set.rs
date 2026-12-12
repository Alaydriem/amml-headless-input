//! `ToolSet`: the tools the hub gets.

use std::path::PathBuf;
use std::sync::Arc;

use amm_client::hub::HubRegistrar;
use amm_client::test_support::FakeHubTable;
use amml_api::testing::FakeGame;
use headless_input_api::ToolSet;
use headless_input_api::port::HostResolver;
use headless_input_core::structs::{ScreenshotLayer, ScreenshotShot};

use crate::support::{FakePort, FakeSetup};

const NAMES: [&str; 20] = [
    "attack",
    "hotbar",
    "join_server",
    "join_world",
    "jump",
    "leave_world",
    "list_worlds",
    "look_at",
    "move",
    "press",
    "release",
    "run_control_file",
    "screenshot",
    "scroll",
    "sneak",
    "sprint",
    "status",
    "stop",
    "turn",
    "use",
];

#[test]
fn tool_set_registers_20_tools_named_headless_() {
    let game = FakeGame::new();
    FakeHubTable::provide(&game.ctx()).unwrap();
    let registrar = HubRegistrar::open(&game.ctx().registry(), "headless").unwrap();
    let set = ToolSet::new(Arc::new(FakePort::plain()), HostResolver::new_shared());

    set.register(&registrar).unwrap();

    let specs = FakeHubTable::tool_specs();
    let mut names: Vec<String> = specs.iter().map(|spec| spec.name.clone()).collect();
    names.sort();
    let expected: Vec<String> = NAMES.iter().map(|name| format!("headless_{name}")).collect();
    assert_eq!(names, expected);
    assert_eq!(specs.len(), ToolSet::<FakePort>::COUNT);
    registrar.close();
}

#[test]
fn every_input_schema_is_an_object_with_properties_and_no_instance() {
    let game = FakeGame::new();
    FakeHubTable::provide(&game.ctx()).unwrap();
    let registrar = HubRegistrar::open(&game.ctx().registry(), "headless").unwrap();
    let set = ToolSet::new(Arc::new(FakePort::plain()), HostResolver::new_shared());
    set.register(&registrar).unwrap();

    for spec in FakeHubTable::tool_specs() {
        let properties = spec.input_schema.get("properties").and_then(|properties| properties.as_object());
        let properties = properties.unwrap_or_else(|| panic!("{} has no properties object", spec.name));
        assert!(!properties.contains_key("instance"), "{}", spec.name);
    }
    registrar.close();
}

#[test]
fn a_screenshot_called_through_the_hub_table_carries_the_whole_image() {
    let game = FakeGame::new();
    FakeHubTable::provide(&game.ctx()).unwrap();
    let registrar = HubRegistrar::open(&game.ctx().registry(), "headless").unwrap();
    let shot = ScreenshotShot {
        png: vec![7; 3_000_000],
        path: PathBuf::from("shots/big.png"),
        width: 3840,
        height: 2160,
        source_width: 3840,
        source_height: 2160,
        layer: ScreenshotLayer::Mods,
    };
    let port = Arc::new(FakePort::new(FakeSetup { screenshot: Some(shot), ..FakeSetup::default() }));
    ToolSet::new(port, HostResolver::new_shared()).register(&registrar).unwrap();

    let (_, reply) = FakeHubTable::call_tool("headless_screenshot", "{}");

    let reply: serde_json::Value = serde_json::from_slice(&reply).unwrap();
    assert_eq!(reply["isError"], false);
    let content = reply["content"].as_array().unwrap();
    let image = content.iter().find_map(|block| block["data"].as_str()).unwrap();
    assert_eq!(image.len(), 4_000_000);
    registrar.close();
}
