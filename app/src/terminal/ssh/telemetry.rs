use serde_json::{json, Value};
use strum_macros::{EnumDiscriminants, EnumIter};
use warp_core::{
    features::FeatureFlag,
    telemetry::{EnablementState, TelemetryEvent, TelemetryEventDesc},
};

use super::saved_hosts::SavedSshHostLaunchSource;

#[derive(Debug, EnumDiscriminants)]
#[strum_discriminants(derive(EnumIter))]
pub enum SavedSshHostTelemetryEvent {
    LaunchStarted {
        source: SavedSshHostLaunchSource,
        has_username: bool,
        has_identity_file: bool,
        uses_custom_port: bool,
    },
    LaunchSubmitted {
        source: SavedSshHostLaunchSource,
    },
    LaunchFailed {
        source: SavedSshHostLaunchSource,
        reason: String,
    },
}

impl TelemetryEvent for SavedSshHostTelemetryEvent {
    fn name(&self) -> &'static str {
        SavedSshHostTelemetryEventDiscriminants::from(self).name()
    }

    fn payload(&self) -> Option<Value> {
        match self {
            Self::LaunchStarted {
                source,
                has_username,
                has_identity_file,
                uses_custom_port,
            } => Some(json!({
                "source": source.telemetry_value(),
                "has_username": has_username,
                "has_identity_file": has_identity_file,
                "uses_custom_port": uses_custom_port,
            })),
            Self::LaunchSubmitted { source } => Some(json!({
                "source": source.telemetry_value(),
            })),
            Self::LaunchFailed { source, reason } => Some(json!({
                "source": source.telemetry_value(),
                "reason": reason,
            })),
        }
    }

    fn description(&self) -> &'static str {
        SavedSshHostTelemetryEventDiscriminants::from(self).description()
    }

    fn enablement_state(&self) -> EnablementState {
        SavedSshHostTelemetryEventDiscriminants::from(self).enablement_state()
    }

    fn contains_ugc(&self) -> bool {
        match self {
            Self::LaunchStarted { .. } | Self::LaunchSubmitted { .. } => false,
            // The failure reason is controlled by Warp's validation/launch code.
            Self::LaunchFailed { .. } => false,
        }
    }

    fn event_descs() -> impl Iterator<Item = Box<dyn TelemetryEventDesc>> {
        warp_core::telemetry::enum_events::<Self>()
    }
}

impl TelemetryEventDesc for SavedSshHostTelemetryEventDiscriminants {
    fn name(&self) -> &'static str {
        match self {
            Self::LaunchStarted => "SavedSshHost.Launch.Started",
            Self::LaunchSubmitted => "SavedSshHost.Launch.Submitted",
            Self::LaunchFailed => "SavedSshHost.Launch.Failed",
        }
    }

    fn description(&self) -> &'static str {
        match self {
            Self::LaunchStarted => "User started launching a saved SSH host",
            Self::LaunchSubmitted => "Saved SSH host command was submitted to a terminal",
            Self::LaunchFailed => "Saved SSH host launch failed before command submission",
        }
    }

    fn enablement_state(&self) -> EnablementState {
        match self {
            Self::LaunchStarted | Self::LaunchSubmitted | Self::LaunchFailed => {
                EnablementState::Flag(FeatureFlag::WarpDriveSshHosts)
            }
        }
    }
}

warp_core::register_telemetry_event!(SavedSshHostTelemetryEvent);
