use headless_input_core::run::{RunState, RunStatus};
use headless_input_core::structs::Capabilities;
use serde::{Deserialize, Serialize};

use super::{FeaturesDto, RunResultDto};

// The JSON form of a `RunStatus`, the reply of the `status` tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusDto {
    // idle, running or live
    pub state: String,
    pub run: Option<u64>,
    pub name: Option<String>,
    pub step: Option<usize>,
    pub ticks_in_step: Option<u32>,
    // the passes each open repeat has finished, outermost first
    pub repeat_passes: Vec<u32>,
    pub ticks: u64,
    pub last: Option<RunResultDto>,
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub dimension: Option<i32>,
    // in_world, title, loading, or the name of the screen the game shows, such as inventory_screen
    pub screen: String,
    // the reads and game calls the game build of this instance gives
    pub features: FeaturesDto,
}

impl StatusDto {
    pub fn new(status: &RunStatus, features: Capabilities) -> Self {
        let state = match status.state {
            RunState::Idle => "idle",
            RunState::Running => "running",
            RunState::Live => "live",
        };
        Self {
            state: state.to_owned(),
            run: status.run.map(|run| run.0),
            name: status.name.as_deref().map(str::to_owned),
            step: status.cursor.map(|cursor| cursor.step),
            ticks_in_step: status.cursor.map(|cursor| cursor.ticks_in_step),
            repeat_passes: status.cursor.map(|cursor| cursor.repeat_passes().to_vec()).unwrap_or_default(),
            ticks: status.ticks,
            last: status.last.as_deref().map(RunResultDto::from),
            position: status.position,
            yaw: status.yaw,
            pitch: status.pitch,
            dimension: status.dimension,
            screen: status.screen.clone(),
            features: FeaturesDto::from(features),
        }
    }
}
