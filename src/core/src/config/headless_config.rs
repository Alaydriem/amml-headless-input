// The settings of the mod; durations are held in ticks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadlessConfig {
    // the longest a goal step may run before the run fails
    pub goal_timeout_ticks: u32,
    // the longest a run may go without progress
    pub watchdog_ticks: u32,
    // a live session ends after this long without a command
    pub live_idle_ticks: u32,
    // the folder of control files; empty is the mod data folder
    pub files_folder: String,
}

impl Default for HeadlessConfig {
    fn default() -> Self {
        Self { goal_timeout_ticks: 600, watchdog_ticks: 100, live_idle_ticks: 600, files_folder: String::new() }
    }
}
