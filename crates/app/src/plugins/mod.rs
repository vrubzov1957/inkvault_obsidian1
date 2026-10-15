pub mod automation;
pub mod manifest;
pub mod proxy;
pub mod read_aloud;
pub mod store;
pub mod transform;
pub mod tts_host;
pub mod worker;

pub use proxy::resolve_proxy;
pub use store::{PluginCatalog, PluginStore};
pub use transform::{TransformInvocation, TransformPlan};
pub use worker::{PluginRunRequest, PluginRunResult, PluginWorker};
