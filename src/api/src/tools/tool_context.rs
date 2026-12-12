use std::path::PathBuf;
use std::sync::Arc;

use amm_client::hub::{HubError, HubReply};
use headless_input_core::control::ControlFile;
use serde_json::{Value, json};

use super::{PortFailure, WorldLookup};
use crate::dto::LiveActionDto;
use crate::port::{HeadlessPort, HostResolver, PortError};

// What every tool of one instance shares: the port of the instance and the host resolver. A tool runs on a hub
// worker, so each method may block.
pub struct ToolContext<P: HeadlessPort> {
    port: Arc<P>,
    resolver: Arc<HostResolver>,
}

impl<P: HeadlessPort> Clone for ToolContext<P> {
    fn clone(&self) -> Self {
        Self { port: Arc::clone(&self.port), resolver: Arc::clone(&self.resolver) }
    }
}

impl<P: HeadlessPort> ToolContext<P> {
    pub fn new(port: Arc<P>, resolver: Arc<HostResolver>) -> Self {
        Self { port, resolver }
    }

    pub fn port(&self) -> &P {
        &self.port
    }

    // the reply of a tool that has nothing to report
    pub fn done() -> HubReply<Value> {
        HubReply::Json(json!({ "ok": true }))
    }

    // ends the active run or live session
    pub fn stop(&self) -> Result<HubReply<Value>, HubError> {
        self.port.stop().map_err(PortFailure::hub)?;
        Ok(Self::done())
    }

    // runs a live action on the instance; a join host is resolved first
    pub fn live(&self, action: LiveActionDto) -> Result<HubReply<Value>, HubError> {
        let worlds = WorldLookup::new(self.port.as_ref());
        self.resolver
            .live(&action, |world| worlds.find(world))
            .map_err(|error| Self::world_failure(&worlds, error))
            .and_then(|action| self.port.live(action))
            .map_err(PortFailure::hub)?;
        Ok(Self::done())
    }

    // checks a control file against the defaults and features of this instance, then starts it
    pub fn run_file(&self, text: &str) -> Result<u64, HubError> {
        let worlds = WorldLookup::new(self.port.as_ref());
        let file: ControlFile = self
            .resolver
            .load_control(text, &self.port.defaults(), &self.port.features(), |world| worlds.find(world))
            .map_err(|error| Self::world_failure(&worlds, error))
            .map_err(PortFailure::hub)?;
        self.port.run_control_file(file).map(|run| run.0).map_err(PortFailure::hub)
    }

    // the file a control path names: an absolute path as given, any other path inside the control folder of this
    // instance
    pub fn control_path(&self, path: &str) -> PathBuf {
        let path = PathBuf::from(path);
        if path.is_absolute() { path } else { self.port.control_folder().join(path) }
    }

    // a world that was not found because the catalog could not be read fails with that read error
    fn world_failure(worlds: &WorldLookup<'_, P>, error: PortError) -> PortError {
        match (&error, worlds.failure()) {
            (PortError::UnknownWorld { .. } | PortError::Bad(_), Some(read)) => read,
            _ => error,
        }
    }
}
