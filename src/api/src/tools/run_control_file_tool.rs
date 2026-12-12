use amm_client::hub::{HubError, HubReply, HubTool};

use super::{PortFailure, ToolContext};
use crate::dto::{RunControlFileArgs, RunStarted};
use crate::port::{HeadlessPort, PortError};

// The `run_control_file` tool. It returns at once with the run id.
pub struct RunControlFileTool<P: HeadlessPort> {
    context: ToolContext<P>,
}

impl<P: HeadlessPort> RunControlFileTool<P> {
    pub fn new(context: ToolContext<P>) -> Self {
        Self { context }
    }

    // the text of the file the arguments name
    fn text(&self, args: RunControlFileArgs) -> Result<String, HubError> {
        match (args.path, args.text) {
            (Some(_), Some(_)) => Err(PortFailure::hub(PortError::Bad("give path or text, not both".to_owned()))),
            (None, Some(text)) => Ok(text),
            (Some(path), None) => {
                let file = self.context.control_path(&path);
                std::fs::read_to_string(&file).map_err(|error| {
                    let why = format!("{} could not be read: {error}", file.display());
                    match error.kind() {
                        std::io::ErrorKind::NotFound => HubError::not_found(why),
                        _ => PortFailure::hub(PortError::Io(why)),
                    }
                })
            }
            (None, None) => {
                Err(PortFailure::hub(PortError::Bad("give the path of a control file, or its text".to_owned())))
            }
        }
    }
}

impl<P: HeadlessPort> HubTool for RunControlFileTool<P> {
    type Args = RunControlFileArgs;
    type Reply = RunStarted;
    const NAME: &'static str = "run_control_file";
    const DESCRIPTION: &'static str = "Run an HCL control file, given as a path or as text. The instance checks it, then starts it. Returns at once with the run id; poll status for the end.";

    fn call(&self, args: RunControlFileArgs) -> Result<HubReply<RunStarted>, HubError> {
        let text = self.text(args)?;
        let run = self.context.run_file(&text)?;
        Ok(HubReply::Json(RunStarted { run }))
    }
}
