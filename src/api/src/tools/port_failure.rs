use amm_client::hub::HubError;

use crate::port::PortError;

// Gives a port error the hub error that keeps its meaning.
pub struct PortFailure;

impl PortFailure {
    pub fn hub(error: PortError) -> HubError {
        match error {
            PortError::Busy => HubError::busy(error.to_string()),
            PortError::Refused(why) => HubError::conflict(why),
            PortError::NotInWorld => HubError::conflict(error.to_string()),
            PortError::Bad(why) => HubError::bad_request(why),
            PortError::UnknownWorld { .. } | PortError::Unresolved { .. } => HubError::bad_request(error.to_string()),
            PortError::Timeout(why) => HubError::timeout(why),
            PortError::Io(why) => HubError::internal(why),
        }
    }
}
