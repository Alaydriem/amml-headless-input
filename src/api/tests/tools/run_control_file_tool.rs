//! `run_control_file`: the check runs with the rules of the instance that runs the file.

use std::sync::Arc;

use amm_client::hub::{HubReply, HubTool};
use headless_input_api::PortError;
use headless_input_api::dto::{RunControlFileArgs, RunStarted};
use headless_input_api::port::HostResolver;
use headless_input_api::tools::{RunControlFileTool, ToolContext};
use headless_input_core::control::{Step, Ticks};
use headless_input_core::run::RunDefaults;
use headless_input_core::structs::Capabilities;

use crate::support::{FakePort, FakeSetup};

const GOOD_FILE: &str = "name = \"square\"\n\nstep \"move\" {\n  hold = [\"forward\"]\n  for  = \"1s\"\n}\n";
const BAD_FILE: &str = "name = \"bad\"\n\nstep \"teleport\" {\n  x = 1\n}\n";
const LEAVE_FILE: &str = "name = \"leave\"\n\nstep \"leave_world\" {}\n";
const JOIN_FILE: &str = "name = \"j\"\n\nstep \"join_server\" {\n  address = \"name.invalid\"\n}\n";

struct Rig;

impl Rig {
    fn tool(port: &Arc<FakePort>) -> RunControlFileTool<FakePort> {
        RunControlFileTool::new(ToolContext::new(Arc::clone(port), HostResolver::new_shared()))
    }

    fn text(text: &str) -> RunControlFileArgs {
        RunControlFileArgs { path: None, text: Some(text.to_owned()) }
    }

    fn path(path: &str) -> RunControlFileArgs {
        RunControlFileArgs { path: Some(path.to_owned()), text: None }
    }
}

#[test]
fn a_good_file_starts_and_returns_the_run_id() {
    let port = Arc::new(FakePort::plain());

    let reply = Rig::tool(&port).call(Rig::text(GOOD_FILE)).unwrap();

    assert_eq!(reply, HubReply::Json(RunStarted { run: 1 }));
    assert!(port.did("run_control_file square"));
}

#[test]
fn bad_control_file_is_tool_error_with_line() {
    let port = Arc::new(FakePort::plain());

    let error = Rig::tool(&port).call(Rig::text(BAD_FILE)).unwrap_err();

    assert_eq!(error.status, 400);
    assert!(error.detail.contains("line 3"), "{}", error.detail);
    assert!(!port.did("run_control_file"));
}

#[test]
fn bare_control_file_name_reads_instance_control_folder() {
    let own = tempfile::tempdir().unwrap();
    std::fs::write(own.path().join("square.hcl"), GOOD_FILE).unwrap();
    let other = tempfile::tempdir().unwrap();
    let with_file = Arc::new(FakePort::new(FakeSetup { folder: own.path().to_path_buf(), ..FakeSetup::default() }));
    let without_file =
        Arc::new(FakePort::new(FakeSetup { folder: other.path().to_path_buf(), ..FakeSetup::default() }));

    let found = Rig::tool(&with_file).call(Rig::path("square.hcl"));
    let missing = Rig::tool(&without_file).call(Rig::path("square.hcl")).unwrap_err();

    assert!(found.is_ok());
    assert!(with_file.did("run_control_file square"));
    assert_eq!(missing.status, 404);
    assert!(missing.detail.contains("square.hcl"), "{}", missing.detail);
    assert!(!without_file.did("run_control_file"));
}

#[test]
fn an_absolute_path_is_read_as_given() {
    let folder = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let file = elsewhere.path().join("square.hcl");
    std::fs::write(&file, GOOD_FILE).unwrap();
    let port = Arc::new(FakePort::new(FakeSetup { folder: folder.path().to_path_buf(), ..FakeSetup::default() }));

    let reply = Rig::tool(&port).call(Rig::path(&file.display().to_string()));

    assert!(reply.is_ok());
}

#[test]
fn path_and_text_together_are_refused() {
    let port = Arc::new(FakePort::plain());
    let args = RunControlFileArgs { path: Some("a.hcl".to_owned()), text: Some(GOOD_FILE.to_owned()) };

    let error = Rig::tool(&port).call(args).unwrap_err();

    assert_eq!(error.status, 400);
}

#[test]
fn control_check_uses_instance_defaults() {
    let defaults = RunDefaults { goal_timeout: Ticks(123), ..RunDefaults::default() };
    let port = Arc::new(FakePort::new(FakeSetup { defaults, ..FakeSetup::default() }));

    Rig::tool(&port).call(Rig::text(LEAVE_FILE)).unwrap();

    let started = port.started();
    assert!(matches!(started[0].steps[0], Step::LeaveWorld { timeout: Ticks(123) }), "{:?}", started[0].steps);
}

#[test]
fn control_check_uses_instance_features() {
    let features = Capabilities { leave: false, ..Capabilities::all() };
    let port = Arc::new(FakePort::new(FakeSetup { features, ..FakeSetup::default() }));

    let error = Rig::tool(&port).call(Rig::text(LEAVE_FILE)).unwrap_err();

    assert_eq!(error.status, 400);
    assert!(!port.did("run_control_file"));
}

#[test]
fn busy_port_is_busy_error() {
    let port = Arc::new(FakePort::new(FakeSetup { run_error: Some(PortError::Busy), ..FakeSetup::default() }));

    let error = Rig::tool(&port).call(Rig::text(GOOD_FILE)).unwrap_err();

    assert_eq!(error.status, 503);
    assert_eq!(error.detail, PortError::Busy.to_string());
}

#[test]
fn a_refused_run_is_a_conflict() {
    let refused = PortError::Refused("a run is active".to_owned());
    let port = Arc::new(FakePort::new(FakeSetup { run_error: Some(refused), ..FakeSetup::default() }));

    let error = Rig::tool(&port).call(Rig::text(GOOD_FILE)).unwrap_err();

    assert_eq!(error.status, 409);
    assert_eq!(error.detail, "a run is active");
}

#[test]
fn unresolvable_join_host_is_bad_request() {
    let port = Arc::new(FakePort::plain());

    let error = Rig::tool(&port).call(Rig::text(JOIN_FILE)).unwrap_err();

    assert_eq!(error.status, 400);
    assert_eq!(error.detail, "could not resolve name.invalid");
    assert!(!port.did("run_control_file"));
}
