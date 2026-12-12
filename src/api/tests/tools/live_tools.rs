//! The live tools: each reaches the port with the action it names, and port errors keep their meaning.

use std::sync::Arc;

use amm_client::hub::HubTool;
use headless_input_api::PortError;
use headless_input_api::dto::{
    HotbarArgs, JoinServerArgs, JoinWorldArgs, MoveArgs, NoArgs, PointerArgs, PressArgs, ScrollArgs,
};
use headless_input_api::port::HostResolver;
use headless_input_api::tools::{
    AttackTool, HotbarTool, JoinServerTool, JoinWorldTool, MoveTool, PressTool, ReleaseTool, ScrollTool, StopTool,
    ToolContext, UseTool,
};
use headless_input_core::structs::{WorldEntry, WorldStorage};

use crate::support::{FakePort, FakeSetup};

struct Rig;

impl Rig {
    fn context(port: &Arc<FakePort>) -> ToolContext<FakePort> {
        ToolContext::new(Arc::clone(port), HostResolver::new_shared())
    }

    fn with_world() -> Arc<FakePort> {
        let world = WorldEntry {
            level_id: "id1".to_owned(),
            name: "Test Flat".to_owned(),
            storage: WorldStorage::User,
            owner: "owner".to_owned(),
            last_played: Some(0),
        };
        Arc::new(FakePort::new(FakeSetup { worlds: vec![world], ..FakeSetup::default() }))
    }
}

#[test]
fn move_holds_the_keys() {
    let port = Arc::new(FakePort::plain());
    let args = MoveArgs { hold: vec!["forward".to_owned()], for_time: Some("2s".to_owned()) };

    MoveTool::new(Rig::context(&port)).call(args).unwrap();

    assert!(port.did("live Hold"), "{:?}", port.calls());
}

#[test]
fn a_move_with_an_unknown_key_is_bad_request() {
    let port = Arc::new(FakePort::plain());
    let args = MoveArgs { hold: vec!["sideways".to_owned()], for_time: None };

    let error = MoveTool::new(Rig::context(&port)).call(args).unwrap_err();

    assert_eq!(error.status, 400);
    assert!(!port.did("live"));
}

#[test]
fn attack_and_use_click_their_own_buttons() {
    let port = Arc::new(FakePort::plain());

    AttackTool::new(Rig::context(&port)).call(PointerArgs::default()).unwrap();
    UseTool::new(Rig::context(&port)).call(PointerArgs { hold: Some("10t".to_owned()) }).unwrap();

    let calls = port.calls();
    assert!(calls[0].contains("Attack"), "{calls:?}");
    assert!(calls[1].contains("Use") && calls[1].contains("hold_ticks: 10"), "{calls:?}");
}

#[test]
fn hotbar_outside_one_to_nine_is_bad_request() {
    let port = Arc::new(FakePort::plain());
    let tool = HotbarTool::new(Rig::context(&port));

    let error = tool.call(HotbarArgs { slot: 10 }).unwrap_err();
    tool.call(HotbarArgs { slot: 9 }).unwrap();

    assert_eq!(error.status, 400);
    assert_eq!(port.calls().len(), 1);
}

#[test]
fn scroll_reaches_the_port() {
    let port = Arc::new(FakePort::plain());

    ScrollTool::new(Rig::context(&port)).call(ScrollArgs { steps: -3 }).unwrap();

    assert!(port.did("live Scroll { steps: -3 }"), "{:?}", port.calls());
}

#[test]
fn stop_and_release_reach_their_own_port_calls() {
    let port = Arc::new(FakePort::plain());

    StopTool::new(Rig::context(&port)).call(NoArgs {}).unwrap();
    ReleaseTool::new(Rig::context(&port)).call(NoArgs {}).unwrap();

    assert_eq!(port.calls(), ["stop", "live Release"]);
}

#[test]
fn press_with_owned_key_is_bad_request() {
    let port = Arc::new(FakePort::plain());
    let tool = PressTool::new(Rig::context(&port));

    let error = tool.call(PressArgs { key: "W".to_owned() }).unwrap_err();
    tool.call(PressArgs { key: "E".to_owned() }).unwrap();

    assert_eq!(error.status, 400);
    assert_eq!(port.calls().len(), 1);
}

#[test]
fn unresolvable_join_host_is_bad_request() {
    let port = Arc::new(FakePort::plain());
    let args = JoinServerArgs { address: "name.invalid".to_owned(), port: None, timeout: None };

    let error = JoinServerTool::new(Rig::context(&port)).call(args).unwrap_err();

    assert_eq!(error.status, 400);
    assert_eq!(error.detail, "could not resolve name.invalid");
    assert!(!port.did("live"));
}

#[test]
fn a_join_server_by_name_reaches_the_port_with_the_address_and_default_port() {
    let port = Arc::new(FakePort::plain());
    let args = JoinServerArgs { address: "localhost".to_owned(), port: None, timeout: None };

    JoinServerTool::new(Rig::context(&port)).call(args).unwrap();

    let calls = port.calls();
    assert!(calls[0].contains("127.0.0.1") && calls[0].contains("19132"), "{calls:?}");
}

#[test]
fn join_world_finds_the_world_of_this_instance() {
    let port = Rig::with_world();
    let tool = JoinWorldTool::new(Rig::context(&port));

    tool.call(JoinWorldArgs { world: "test flat".to_owned(), timeout: None }).unwrap();
    let unknown = tool.call(JoinWorldArgs { world: "Nope".to_owned(), timeout: None }).unwrap_err();

    assert!(port.calls().iter().any(|call| call.starts_with("live JoinWorld") && call.contains("\"id1\"")));
    assert_eq!(unknown.status, 400);
    assert_eq!(unknown.detail, "no world named \"Nope\"");
}

#[test]
fn port_errors_keep_their_meaning() {
    let cases = [
        (PortError::Busy, 503),
        (PortError::NotInWorld, 409),
        (PortError::Refused("no".to_owned()), 409),
        (PortError::Bad("no".to_owned()), 400),
        (PortError::Timeout("slow".to_owned()), 504),
        (PortError::Io("disk".to_owned()), 500),
    ];
    for (error, status) in cases {
        let port = Arc::new(FakePort::new(FakeSetup { live_error: Some(error.clone()), ..FakeSetup::default() }));

        let failed = ScrollTool::new(Rig::context(&port)).call(ScrollArgs { steps: 1 }).unwrap_err();

        assert_eq!(failed.status, status, "{error:?}");
    }
}
