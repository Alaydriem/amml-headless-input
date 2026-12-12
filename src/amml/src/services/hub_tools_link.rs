use amm_client::hub::{AmmHubTable, HubRegistrar, HubSdkError};
use amml_api::{Provided, Registry};
use headless_input_api::tools::ToolSet;

use crate::services::LocalPort;

// The tools of this instance in the manager's hub. They are registered when the hub table is ready and dropped when the
// table goes or the mod is disabled. A missing hub table is logged once; the tools simply stay away
pub struct HubToolsLink {
    tools: ToolSet<LocalPort>,
    registrar: Option<HubRegistrar>,
    missing_logged: bool,
}

impl HubToolsLink {
    // the module name the hub knows the tools by: they are `headless_<tool>`
    pub const MODULE: &'static str = "headless";

    pub fn new(tools: ToolSet<LocalPort>) -> Self {
        Self { tools, registrar: None, missing_logged: false }
    }

    // whether the tools are registered now
    pub fn is_registered(&self) -> bool {
        self.registrar.is_some()
    }

    // whether `name` is the table this link reacts to
    pub fn is_hub_table(name: &str) -> bool {
        name == AmmHubTable::NAME
    }

    // the hub table is there (a provider became ready, or it was in the registry already): registers the tools unless
    // they are registered. A refusal leaves nothing in the hub
    pub fn on_ready(&mut self, registry: &Registry) {
        if self.registrar.is_some() {
            return;
        }
        match self.register(registry) {
            Ok(registrar) => {
                self.registrar = Some(registrar);
                curia::info!("the headless tools are registered in the hub", { tools: ToolSet::<LocalPort>::COUNT });
            }
            Err(HubSdkError::TableMissing) => {
                if !self.missing_logged {
                    self.missing_logged = true;
                    curia::info!("the mod manager hub is not available; the headless tools are not registered");
                }
            }
            Err(error) => curia::warn!("the hub refused the headless tools", { error: error.to_string() }),
        }
    }

    // the hub table is going: the registrar is dropped without a call to the table
    pub fn on_gone(&mut self) {
        if let Some(registrar) = self.registrar.take() {
            registrar.forget();
        }
    }

    // removes the tools from the hub. The host close returns at once; a call that still runs holds its own reference
    pub fn close(&mut self) {
        if let Some(registrar) = self.registrar.take() {
            registrar.close();
        }
    }

    fn register(&self, registry: &Registry) -> Result<HubRegistrar, HubSdkError> {
        let registrar = HubRegistrar::open(registry, Self::MODULE)?;
        match self.tools.register(&registrar) {
            Ok(()) => Ok(registrar),
            Err(error) => {
                registrar.close();
                Err(error)
            }
        }
    }
}
