use schemars::JsonSchema;
use serde::Deserialize;

// The arguments of `run_control_file`: a path to a control file, or its text.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
pub struct RunControlFileArgs {
    /// The path of an HCL control file, read by the mod. A path that is not absolute, such as a bare file name, is
    /// read from the control folder of the instance (the files.folder setting).
    pub path: Option<String>,
    /// The HCL text of a control file.
    pub text: Option<String>,
}
