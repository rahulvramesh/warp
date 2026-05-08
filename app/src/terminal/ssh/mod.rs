use std::time::Duration;

pub mod error;
pub mod install_tmux;
pub mod root_access;
pub mod saved_hosts;
pub mod ssh_detection;
pub mod telemetry;
pub mod util;
pub mod warpify;

pub const SSH_WARPIFY_TIMEOUT_DURATION: Duration = Duration::from_secs(8);
