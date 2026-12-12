use serde::{Deserialize, Serialize};

// Why a port call failed. A tool turns it into a hub error. Refused, Bad, Timeout and Io give their inner text; the
// others give the `Display` text. The reply text is "<title>: <detail>".
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum PortError {
    #[error("the player is not in a world")]
    NotInWorld,
    #[error("the instance is busy; try again")]
    Busy,
    #[error("refused: {0}")]
    Refused(String),
    #[error("bad request: {0}")]
    Bad(String),
    #[error("timed out: {0}")]
    Timeout(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("no world named \"{world}\"")]
    UnknownWorld { world: String },
    #[error("could not resolve {host}")]
    Unresolved { host: String },
}
