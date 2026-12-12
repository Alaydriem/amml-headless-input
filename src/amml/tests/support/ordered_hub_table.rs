use std::sync::{Arc, Mutex, PoisonError};

use alaydriem_headless_input::services::{CommandInbox, LocalPort};
use amm_abi::types::{AmmHubOwner, AmmHubTable, AmmStatus};
use amm_client::test_support::FakeHubTable;
use amml_api::{ApiError, Ctx};
use headless_input_api::port::{HeadlessPort, PortError};

// the port the table asks when the mod closes its hub tools
static PORT: Mutex<Option<Arc<LocalPort>>> = Mutex::new(None);
// what that port answered at the close
static ANSWER: Mutex<Option<bool>> = Mutex::new(None);

// The fake hub table, except that its `close` first makes a call on the local port, as a tool call that runs on the
// host's worker would. It tells whether the inbox was closed by then
pub struct OrderedHubTable;

impl OrderedHubTable {
    // provides the table into the registry of `ctx`; `port` is what `close` calls
    pub fn provide(ctx: &Ctx, port: Arc<LocalPort>) -> Result<(), ApiError> {
        static TABLE: AmmHubTable = AmmHubTable { close: Some(OrderedHubTable::close), ..FakeHubTable::TABLE };
        *PORT.lock().unwrap_or_else(PoisonError::into_inner) = Some(port);
        ctx.registry().provide(&TABLE)
    }

    // whether the port refused the call at the close because the inbox was closed; None when `close` did not run
    pub fn inbox_was_closed() -> Option<bool> {
        *ANSWER.lock().unwrap_or_else(PoisonError::into_inner)
    }

    unsafe extern "C" fn close(owner: AmmHubOwner) -> AmmStatus {
        let port = PORT.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some(port) = port {
            let answer = port.stop();
            let closed = matches!(answer, Err(PortError::Refused(ref why)) if why == CommandInbox::CLOSED);
            *ANSWER.lock().unwrap_or_else(PoisonError::into_inner) = Some(closed);
        }
        match FakeHubTable::TABLE.close {
            // SAFETY: the table's own close takes a plain owner value
            Some(close) => unsafe { close(owner) },
            None => AmmStatus::Ok,
        }
    }
}
