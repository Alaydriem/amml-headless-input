use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use headless_input_api::{HeadlessPort, PortError};
use headless_input_core::control::ControlFile;
use headless_input_core::run::{LiveAction, RunDefaults, RunId, RunState, RunStatus};
use headless_input_core::structs::{Capabilities, ScreenshotRequest, ScreenshotShot, WorldCatalog, WorldEntry};

// How a `FakePort` answers.
pub struct FakeSetup {
    pub features: Capabilities,
    pub defaults: RunDefaults,
    // what `run_control_file` fails with
    pub run_error: Option<PortError>,
    // what `live` fails with
    pub live_error: Option<PortError>,
    // what `control_folder` answers
    pub folder: PathBuf,
    // what `worlds` answers
    pub worlds: Vec<WorldEntry>,
    // what `screenshot` answers; `None` refuses
    pub screenshot: Option<ScreenshotShot>,
}

impl Default for FakeSetup {
    fn default() -> Self {
        Self {
            features: Capabilities::all(),
            defaults: RunDefaults::default(),
            run_error: None,
            live_error: None,
            folder: std::env::temp_dir(),
            worlds: Vec::new(),
            screenshot: None,
        }
    }
}

// A port that records each call and returns canned values.
pub struct FakePort {
    calls: Mutex<Vec<String>>,
    started: Mutex<Vec<ControlFile>>,
    setup: FakeSetup,
    next_run: AtomicU64,
}

impl FakePort {
    pub fn new(setup: FakeSetup) -> Self {
        Self { calls: Mutex::new(Vec::new()), started: Mutex::new(Vec::new()), setup, next_run: AtomicU64::new(1) }
    }

    pub fn plain() -> Self {
        Self::new(FakeSetup::default())
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    // the control files `run_control_file` was given
    pub fn started(&self) -> Vec<ControlFile> {
        self.started.lock().unwrap().clone()
    }

    pub fn did(&self, prefix: &str) -> bool {
        self.calls().iter().any(|call| call.starts_with(prefix))
    }

    fn record(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
}

impl HeadlessPort for FakePort {
    fn run_control_file(&self, file: ControlFile) -> Result<RunId, PortError> {
        self.record(format!("run_control_file {}", file.name));
        self.started.lock().unwrap().push(file);
        if let Some(error) = &self.setup.run_error {
            return Err(error.clone());
        }
        Ok(RunId(self.next_run.fetch_add(1, Ordering::SeqCst)))
    }

    fn stop(&self) -> Result<(), PortError> {
        self.record("stop".to_owned());
        Ok(())
    }

    fn status(&self) -> RunStatus {
        self.record("status".to_owned());
        RunStatus {
            state: RunState::Idle,
            run: None,
            name: None,
            cursor: None,
            ticks: 0,
            last: None,
            position: [1.0, 64.0, 2.0],
            yaw: 90.0,
            pitch: 0.0,
            dimension: Some(0),
            screen: "in_world".to_owned(),
        }
    }

    fn live(&self, action: LiveAction) -> Result<(), PortError> {
        self.record(format!("live {action:?}"));
        match &self.setup.live_error {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    fn features(&self) -> Capabilities {
        self.setup.features
    }

    fn defaults(&self) -> RunDefaults {
        self.setup.defaults
    }

    fn worlds(&self) -> Result<WorldCatalog, PortError> {
        self.record("worlds".to_owned());
        Ok(WorldCatalog::new(self.setup.worlds.clone()))
    }

    fn control_folder(&self) -> PathBuf {
        self.setup.folder.clone()
    }

    fn screenshot(&self, _request: ScreenshotRequest) -> Result<ScreenshotShot, PortError> {
        self.record("screenshot".to_owned());
        self.setup.screenshot.clone().ok_or_else(|| PortError::Refused("no screenshot in this fake".to_owned()))
    }
}
