use std::sync::{Arc, Mutex, PoisonError};

use curia::{Dispatcher, Level, LogEvent, Logger, Sink};

// A log sink that keeps what the process logs, for a test that reads its own log lines. The logger installs once per
// process, so a test that uses it runs in its own process
pub struct CaptureSink {
    lines: Arc<Mutex<Vec<(Level, String)>>>,
}

impl CaptureSink {
    // installs the sink as the process logger; the lines it keeps
    pub fn install() -> Arc<Mutex<Vec<(Level, String)>>> {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = Self { lines: Arc::clone(&lines) };
        let installed = Logger::install(Box::new(Dispatcher::new(vec![sink])));
        assert!(installed.is_ok(), "the logger was installed already");
        lines
    }

    // how many lines of `level` were logged
    pub fn count(lines: &Mutex<Vec<(Level, String)>>, level: Level) -> usize {
        lines.lock().unwrap_or_else(PoisonError::into_inner).iter().filter(|(seen, _)| *seen == level).count()
    }
}

impl Sink for CaptureSink {
    fn level(&self) -> Level {
        Level::Trace
    }

    fn emit(&self, event: &LogEvent) {
        self.lines.lock().unwrap_or_else(PoisonError::into_inner).push((event.level, event.message.clone()));
    }
}
