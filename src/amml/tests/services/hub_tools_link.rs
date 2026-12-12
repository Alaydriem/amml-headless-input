use alaydriem_headless_input::services::{HeadlessRuntime, HubToolsLink, LocalPort};
use amm_client::test_support::FakeHubTable;
use amml_api::testing::FakeGame;
use curia::Level;
use headless_input_api::ToolSet;
use headless_input_api::port::HostResolver;

use crate::support::{CaptureSink, RuntimeDirs};

// a link over the tools of a runtime's local port, and the fake loader whose registry it registers in
struct Rig {
    game: FakeGame,
    link: HubToolsLink,
}

impl Rig {
    fn new() -> Self {
        let runtime = HeadlessRuntime::new(RuntimeDirs::folders());
        let tools = ToolSet::<LocalPort>::new(runtime.local_port(LocalPort::WAIT), HostResolver::new_shared());
        Self { game: FakeGame::new(), link: HubToolsLink::new(tools) }
    }

    fn with_hub() -> Self {
        let rig = Self::new();
        assert!(FakeHubTable::provide(&rig.game.ctx()).is_ok());
        rig
    }

    fn ready(&mut self) {
        let registry = self.game.ctx().registry();
        self.link.on_ready(&registry);
    }

    fn opened() -> usize {
        FakeHubTable::calls().iter().filter(|call| **call == "open").count()
    }
}

#[test]
fn registers_on_provider_ready() {
    let mut rig = Rig::with_hub();
    assert!(!rig.link.is_registered());

    rig.ready();

    assert!(rig.link.is_registered());
    let names = FakeHubTable::tool_specs().into_iter().map(|tool| tool.name).collect::<Vec<_>>();
    assert_eq!(names.len(), ToolSet::<LocalPort>::COUNT);
    assert!(names.iter().all(|name| name.starts_with("headless_")), "{names:?}");
    assert!(names.contains(&"headless_run_control_file".to_owned()), "{names:?}");
}

#[test]
fn a_second_ready_does_not_register_twice() {
    let mut rig = Rig::with_hub();
    rig.ready();

    rig.ready();

    assert_eq!(Rig::opened(), 1);
    assert_eq!(FakeHubTable::held(), ToolSet::<LocalPort>::COUNT);
}

#[test]
fn gone_forgets_without_table_call() {
    let mut rig = Rig::with_hub();
    rig.ready();

    rig.link.on_gone();

    assert!(!rig.link.is_registered());
    assert!(!FakeHubTable::calls().contains(&"close"), "{:?}", FakeHubTable::calls());
}

#[test]
fn ready_again_registers_again() {
    let mut rig = Rig::with_hub();
    rig.ready();
    rig.link.on_gone();
    FakeHubTable::host_close();
    assert_eq!(FakeHubTable::held(), 0);

    rig.ready();

    assert!(rig.link.is_registered());
    assert_eq!(Rig::opened(), 2);
    assert_eq!(FakeHubTable::held(), ToolSet::<LocalPort>::COUNT);
}

#[test]
fn close_removes_the_tools_from_the_hub() {
    let mut rig = Rig::with_hub();
    rig.ready();

    rig.link.close();

    assert!(!rig.link.is_registered());
    assert_eq!(FakeHubTable::held(), 0);
    assert!(FakeHubTable::calls().contains(&"close"));
}

#[test]
fn close_without_registration_calls_nothing() {
    let mut rig = Rig::with_hub();

    rig.link.close();

    assert!(FakeHubTable::calls().is_empty(), "{:?}", FakeHubTable::calls());
}

#[test]
fn a_refusing_hub_leaves_nothing_registered() {
    let mut rig = Rig::with_hub();
    FakeHubTable::refuse_registrations(amm_abi::types::AmmStatus::Busy);

    rig.ready();

    assert!(!rig.link.is_registered());
    assert_eq!(FakeHubTable::held(), 0);
    assert!(FakeHubTable::calls().contains(&"close"));
}

#[test]
fn no_hub_table_means_no_error_log_spam() {
    let lines = CaptureSink::install();
    let mut rig = Rig::new();

    for _ in 0..5 {
        rig.ready();
    }

    assert!(!rig.link.is_registered());
    assert!(CaptureSink::count(&lines, Level::Info) <= 1, "{lines:?}");
    assert_eq!(CaptureSink::count(&lines, Level::Warn), 0, "{lines:?}");
    assert_eq!(CaptureSink::count(&lines, Level::Error), 0, "{lines:?}");
}
